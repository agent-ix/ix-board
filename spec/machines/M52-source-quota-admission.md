---
id: M52
title: "Source quota admission"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/ix-board/E222
  - type: consumes
    target: ix://agent-ix/ix-board/E231
  - type: consumes
    target: ix://agent-ix/ix-board/E232
  - type: consumes
    target: ix://agent-ix/ix-board/E234
  - type: consumes
    target: ix://agent-ix/ix-board/E235
  - type: consumes
    target: ix://agent-ix/ix-board/E236
  - type: raises
    target: ix://agent-ix/dev-team/E002
  - type: raises
    target: ix://agent-ix/ix-board/E233
  - type: raises
    target: ix://agent-ix/ix-board/E236
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M52-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "NoEvidence",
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
    }
  ],
  "transitions": [
    {
      "id": "M52_T01_E222_actor_1_0",
      "operation": "M52_T01_E222_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T02_E231_actor_2_1",
      "operation": "M52_T02_E231_actor_2_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T02_E231_actor_2_2",
      "operation": "M52_T02_E231_actor_2_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T02_E231_actor_2_3",
      "operation": "M52_T02_E231_actor_2_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T02_E231_actor_2_4",
      "operation": "M52_T02_E231_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T03_E231_actor_2_5",
      "operation": "M52_T03_E231_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T03_E231_actor_2_6",
      "operation": "M52_T03_E231_actor_2_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T03_E231_actor_2_7",
      "operation": "M52_T03_E231_actor_2_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T03_E231_actor_2_8",
      "operation": "M52_T03_E231_actor_2_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T04_E232_actor_1_9",
      "operation": "M52_T04_E232_actor_1_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T04_E231_actor_1_10",
      "operation": "M52_T04_E231_actor_1_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T05_E232_actor_1_11",
      "operation": "M52_T05_E232_actor_1_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T05_E232_actor_1_12",
      "operation": "M52_T05_E232_actor_1_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T05_E231_actor_1_13",
      "operation": "M52_T05_E231_actor_1_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T05_E231_actor_1_14",
      "operation": "M52_T05_E231_actor_1_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T06_E231_actor_1_15",
      "operation": "M52_T06_E231_actor_1_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T06_E234_actor_1_16",
      "operation": "M52_T06_E234_actor_1_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T07_E231_actor_1_17",
      "operation": "M52_T07_E231_actor_1_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T07_E234_actor_1_18",
      "operation": "M52_T07_E234_actor_1_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T08_E231_actor_1_19",
      "operation": "M52_T08_E231_actor_1_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T08_E234_actor_1_20",
      "operation": "M52_T08_E234_actor_1_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M52_T09_E002_actor_3_21",
      "operation": "M52_T09_E002_actor_3_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_3",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/dev-team/E002"
      ]
    },
    {
      "id": "M52_T09_E002_actor_3_22",
      "operation": "M52_T09_E002_actor_3_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_3",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/dev-team/E002"
      ]
    },
    {
      "id": "M52_T09_E002_actor_3_23",
      "operation": "M52_T09_E002_actor_3_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_3",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/dev-team/E002"
      ]
    },
    {
      "id": "M52_T10_E222_actor_1_24",
      "operation": "M52_T10_E222_actor_1_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T11_E235_actor_2_25",
      "operation": "M52_T11_E235_actor_2_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_26",
      "operation": "M52_T11_E235_actor_2_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_27",
      "operation": "M52_T11_E235_actor_2_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_28",
      "operation": "M52_T11_E235_actor_2_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_29",
      "operation": "M52_T11_E235_actor_2_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_30",
      "operation": "M52_T11_E235_actor_2_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T11_E235_actor_2_31",
      "operation": "M52_T11_E235_actor_2_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T12_E231_actor_2_32",
      "operation": "M52_T12_E231_actor_2_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T13_E236_actor_3_33",
      "operation": "M52_T13_E236_actor_3_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_34",
      "operation": "M52_T14_E236_actor_3_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_35",
      "operation": "M52_T14_E236_actor_3_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_36",
      "operation": "M52_T14_E236_actor_3_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_37",
      "operation": "M52_T14_E236_actor_3_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_38",
      "operation": "M52_T14_E236_actor_3_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_39",
      "operation": "M52_T14_E236_actor_3_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T14_E236_actor_3_40",
      "operation": "M52_T14_E236_actor_3_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T15_E232_actor_1_41",
      "operation": "M52_T15_E232_actor_1_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T16_E236_actor_3_42",
      "operation": "M52_T16_E236_actor_3_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_3",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "M52_T17_E231_actor_2_43",
      "operation": "M52_T17_E231_actor_2_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_44",
      "operation": "M52_T17_E231_actor_2_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_45",
      "operation": "M52_T17_E231_actor_2_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_46",
      "operation": "M52_T17_E231_actor_2_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_47",
      "operation": "M52_T17_E231_actor_2_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_48",
      "operation": "M52_T17_E231_actor_2_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_49",
      "operation": "M52_T17_E231_actor_2_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T17_E231_actor_2_50",
      "operation": "M52_T17_E231_actor_2_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T18_E232_actor_1_51",
      "operation": "M52_T18_E232_actor_1_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_52",
      "operation": "M52_T18_E232_actor_1_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_53",
      "operation": "M52_T18_E232_actor_1_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_54",
      "operation": "M52_T18_E232_actor_1_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_55",
      "operation": "M52_T18_E232_actor_1_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_56",
      "operation": "M52_T18_E232_actor_1_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_57",
      "operation": "M52_T18_E232_actor_1_57",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T18_E232_actor_1_58",
      "operation": "M52_T18_E232_actor_1_58",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M52_T19_E231_actor_4_59",
      "operation": "M52_T19_E231_actor_4_59",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_60",
      "operation": "M52_T19_E231_actor_4_60",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_61",
      "operation": "M52_T19_E231_actor_4_61",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_62",
      "operation": "M52_T19_E231_actor_4_62",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_63",
      "operation": "M52_T19_E231_actor_4_63",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_64",
      "operation": "M52_T19_E231_actor_4_64",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_65",
      "operation": "M52_T19_E231_actor_4_65",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M52_T19_E231_actor_4_66",
      "operation": "M52_T19_E231_actor_4_66",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E231",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M52-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M52_T01_E222_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T02_E231_actor_2_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T02_E231_actor_2_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T02_E231_actor_2_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T02_E231_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T03_E231_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T03_E231_actor_2_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T03_E231_actor_2_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T03_E231_actor_2_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T04_E232_actor_1_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T04_E231_actor_1_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T05_E232_actor_1_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T05_E232_actor_1_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T05_E231_actor_1_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T05_E231_actor_1_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T06_E231_actor_1_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T06_E234_actor_1_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T07_E231_actor_1_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T07_E234_actor_1_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T08_E231_actor_1_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T08_E234_actor_1_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T09_E002_actor_3_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T09_E002_actor_3_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T09_E002_actor_3_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T10_E222_actor_1_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T11_E235_actor_2_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T12_E231_actor_2_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T13_E236_actor_3_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T14_E236_actor_3_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T15_E232_actor_1_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T16_E236_actor_3_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T17_E231_actor_2_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_57",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T18_E232_actor_1_58",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_59",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_60",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_61",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_62",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_63",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_64",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_65",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M52_T19_E231_actor_4_66",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M52-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "evidence",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E231",
      "expires_as": "ix://agent-ix/dev-team/E002",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "reset",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E231",
      "expires_as": "ix://agent-ix/ix-board/E236",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E236"
      ]
    },
    {
      "id": "backoff",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E235",
      "expires_as": "ix://agent-ix/ix-board/E236",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E236"
      ]
    }
  ]
}
---
# M52. Source quota admission

New SPEC for SWM-1562. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board source admission (`quota.rs`, `quota_decision.rs`). **Subject:** one quota identity, one dimension (requests, complexity, endpoint-specific) and one reset generation. **Spec home:** `ix-board/spec/machines/quota-admission/`. **Initial:** NoEvidence. **Terminal:** none; continuous.

The state is evaluated per dimension. A request is admitted only when every applicable dimension admits it. BackgroundHeld and ServerReserveHeld are the two held forms of fresh server evidence.

```mermaid
stateDiagram-v2
    [*] --> NoEvidence
    NoEvidence --> FallbackActive: first request
    NoEvidence --> FreshServerEvidence: E231
    FallbackActive --> FreshServerEvidence: E231
    FreshServerEvidence --> BackgroundHeld: E232 or E231 at operator floor
    FreshServerEvidence --> ServerReserveHeld: E232 or E231 at common reserve
    BackgroundHeld --> FreshServerEvidence: E231 or E234 above floor
    BackgroundHeld --> ServerReserveHeld: E232 or E231
    ServerReserveHeld --> BackgroundHeld: E231 or E234
    FreshServerEvidence --> ExpiredEvidence: E002
    BackgroundHeld --> ExpiredEvidence: E002
    ServerReserveHeld --> ExpiredEvidence: E002
    ExpiredEvidence --> FallbackActive: next request
    ExpiredEvidence --> FreshServerEvidence: E231
    FreshServerEvidence --> ServerBackoff: E235
    FallbackActive --> ServerBackoff: E235
    ServerBackoff --> NoEvidence: E236
    FreshServerEvidence --> NoEvidence: E236
    FallbackActive --> EvidenceInvalid: E231 malformed
    FreshServerEvidence --> EvidenceInvalid: E231 contradictory
    EvidenceInvalid --> FreshServerEvidence: E231 valid
    EvidenceInvalid --> NoEvidence: E236
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M52-T01 | NoEvidence | E222 `source.requested` reaching admission | Quota gate | no usable server evidence for the dimension | FallbackActive | Use the local allocation with a protected operator share | none |
| M52-T02 | NoEvidence, FallbackActive, ExpiredEvidence, EvidenceInvalid | E231 `quota.evidence_observed` | Provider adapter | G52.1 | FreshServerEvidence | Store capacity, effective remaining, reset time | none |
| M52-T03 | FallbackActive, FreshServerEvidence, BackgroundHeld, ServerReserveHeld | E231 | Provider adapter | G52.1 false and the defect affects safe admission | EvidenceInvalid | Safety refusal with the precise cause | E233 on the next request |
| M52-T04 | FreshServerEvidence | E232 `quota.reserved` or E231 | Quota gate | G52.3 false, G52.2 true (usable minus operator reserve is exhausted) | BackgroundHeld | Background requests held; operator requests admitted | E233 for background callers |
| M52-T05 | FreshServerEvidence, BackgroundHeld | E232 or E231 | Quota gate | G52.2 false (usable is exhausted) | ServerReserveHeld | All callers held | E233 |
| M52-T06 | BackgroundHeld | E231 or E234 `quota.settled` | Quota gate | G52.3 true again | FreshServerEvidence | none | none |
| M52-T07 | ServerReserveHeld | E231 or E234 | Quota gate | G52.2 true, G52.3 false | BackgroundHeld | none | none |
| M52-T08 | ServerReserveHeld | E231 or E234 | Quota gate | G52.3 true | FreshServerEvidence | none | none |
| M52-T09 | FreshServerEvidence, BackgroundHeld, ServerReserveHeld | E002 `evidence.expired` | Quota clock | evidence older than its approved freshness horizon (never past reset; missing approval holds admission) | ExpiredEvidence | none | E002 |
| M52-T10 | ExpiredEvidence | E222 reaching admission | Quota gate | no new evidence | FallbackActive | Conservative local fallback | none |
| M52-T11 | any except ServerBackoff | E235 `quota.backoff_started` | Provider adapter | explicit rate limit, HTTP 429 or GraphQL rate-limit error | ServerBackoff | Persist reset and next-eligible time; jitter for background recovery | E233 to applicable callers |
| M52-T12 | ServerBackoff | E231 | Provider adapter | any authenticated same-pool response; backoff remains active | ServerBackoff | Store the evidence; backoff outlives the freshness horizon | none |
| M52-T13 | ServerBackoff | E236 `quota.window_changed` | Quota clock | recorded backoff expiry or reset passed | NoEvidence | Start a new reset generation; outstanding reservations of the old window settle against it (M53) | E236 |
| M52-T14 | any except ServerBackoff | E236 | Quota clock | provider reset passed | NoEvidence | New reset generation | E236 |
| M52-T15 | FallbackActive | E232 | Quota gate | fallback allowance exhausted | FallbackActive | Hold with `FallbackWindow`; one bounded operator refresh probe may re-establish server evidence if no backoff is known (T1 8.4) | E233 |
| M52-T16 | EvidenceInvalid | E236 | Quota clock | reset passed | NoEvidence | none | E236 |
| M52-T17 | any | E231 with an older response time than the stored evidence | Provider adapter | out-of-order response | unchanged | Ignore for state; keep for the request record | none |

| M52-T18 | any | E232 admission requested | Quota gate | approved reserve/horizon/fallback policy missing, unknown or stale | unchanged | Hold caller; no reservation or provider request; name policy owner | E233 |
| M52-T19 | any | E231 after interruption | Quota recovery | stored pool and reset generation match authoritative evidence | unchanged | Recompute from persisted reservations, ignoring already settled identities; no refund from silence | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G52.1 | Server evidence for this dimension is well formed, belongs to this quota identity and reset generation, and does not contradict stored evidence | Provider response headers or body, provider adapter | EvidenceInvalid (T03) only if it affects safe admission; otherwise fallback |
| G52.2 | `cost <= effective_remaining - server_reserve`, with outstanding reservations subtracted once | Stored evidence plus M53 reservations | Hold |
| G52.3 | `cost <= effective_remaining - server_reserve - operator_reserve` | same | Hold background |

D083 provisionally adopts T1 starting request reserves: common headroom250 requests, additional operator share500 requests, and positive server-evidence freshness60 seconds bounded by verified provider reset. The coordinator adopted these on2026-12-30; an explicit owner override supersedes them. Other quota dimensions retain their declared configured reserve policy; request counts are not coerced into complexity units.

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Evidence freshness horizon | M52 | E002 |
| Provider reset time | M52, from provider evidence | E236 |
| Backoff expiry | M52, from provider evidence | E236 |

## Behavioral invariants

1. Fresh server evidence governs. The local historical counter is visible for diagnosis and does not veto a dimension that has usable server evidence.
2. Dimensions are decided separately: fresh request evidence with absent complexity evidence uses server requests and fallback complexity.
3. Background work stops at the operator floor; operator work stops at the common reserve.
4. A caller label cannot raise its class.
5. A known provider backoff holds applicable callers until its recorded expiry.
6. Credential identity is the real quota scope; unrelated organizations are never pooled.

## Existing code

| Code | Disposition |
|---|---|
| `QuotaGate`, `QuotaConfig`, `QuotaDecision`, `QuotaDimension`, reservations, settlement, backoff handling, writer fencing, `linear_request_events` | Kept |
| `QuotaGate::evaluate` local-window check before server evidence (`LocalWindowHeld` with server capacity available) | Kept: base1d2a687c QuotaGate::govern already selects server evidence first and uses local allocation only without it; new credential/model policy bindings remain changes |
| FR-032 admission table (audit 02 row 32: the closest thing to a design in the repo) | Kept as the source of the variant names; the rows above replace "derived state with precedence" |
| `team_metrics` guard (40 requests, 1,000 cost units per hour) | Kept as a stricter guard on the shared transport |
| Factory panel's own Linear gate and retry | Removed; uses this machine (T3 9.7) |

## Checks

- Reachable: NoEvidence initial; FallbackActive T01; FreshServerEvidence T02; BackgroundHeld T04; ServerReserveHeld T05; ExpiredEvidence T09; ServerBackoff T11; EvidenceInvalid T03.
- Every state has an exit (continuous machine, no terminal).
- Events E231 to E236: all used. E233 is an output. Added: E002, E222 as the request trigger.



## Authority dispositions

D083 provisionally adopts common request reserve250, additional operator request reserve500 and positive-capacity evidence horizon60s (bounded by provider reset), unless the owner overrides. Bind the current local model/policy revision, actual quota identity and configured dimension policy; absence/mismatch/unknown override still holds the affected admission. Existing configured fallback allocation is recorded separately from these new starting parameters. Known backoff survives freshness expiry; no policy grants unavailable provider capacity.

## Input and output closure

Catalogue events named in rows: E002, E222, E231, E232, E233, E234, E235, E236. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| quota_identity | String | 0..1 |  |
| dimension | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| capacity | Integer | 0..1 | min: 0 |
| effective_remaining | Integer | 0..1 | min: 0 |
| outstanding_reservations | Integer | 0..1 | min: 0 |
| common_reserve | Integer | 0..1 | min: 0 |
| operator_reserve | Integer | 0..1 | min: 0 |
| approved_policy_revision | String | 0..1 |  |
| server_evidence_at | Timestamp | 0..1 |  |
| evidence_fresh_until | Timestamp | 0..1 |  |
| backoff_until | Timestamp | 0..1 |  |
| eligible_M52_T01 | Boolean | 1..1 | |
| eligible_M52_T02 | Boolean | 1..1 | |
| eligible_M52_T03 | Boolean | 1..1 | |
| eligible_M52_T04 | Boolean | 1..1 | |
| eligible_M52_T05 | Boolean | 1..1 | |
| eligible_M52_T06 | Boolean | 1..1 | |
| eligible_M52_T07 | Boolean | 1..1 | |
| eligible_M52_T08 | Boolean | 1..1 | |
| eligible_M52_T09 | Boolean | 1..1 | |
| eligible_M52_T10 | Boolean | 1..1 | |
| eligible_M52_T11 | Boolean | 1..1 | |
| eligible_M52_T12 | Boolean | 1..1 | |
| eligible_M52_T13 | Boolean | 1..1 | |
| eligible_M52_T14 | Boolean | 1..1 | |
| eligible_M52_T15 | Boolean | 1..1 | |
| eligible_M52_T16 | Boolean | 1..1 | |
| eligible_M52_T17 | Boolean | 1..1 | |
| eligible_M52_T18 | Boolean | 1..1 | |
| eligible_M52_T19 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M52_T01_E222_actor_1_0

Binding M52_T01_E222_actor_1_0 additionally requires the exact authenticated actor/event and source row M52_T01. eligible_M52_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T01 = true and self.current_state = "NoEvidence" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T02_E231_actor_2_1

Binding M52_T02_E231_actor_2_1 additionally requires the exact authenticated actor/event and source row M52_T02. eligible_M52_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T02 = true and self.current_state = "NoEvidence" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T02_E231_actor_2_2

Binding M52_T02_E231_actor_2_2 additionally requires the exact authenticated actor/event and source row M52_T02. eligible_M52_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T02 = true and self.current_state = "FallbackActive" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T02_E231_actor_2_3

Binding M52_T02_E231_actor_2_3 additionally requires the exact authenticated actor/event and source row M52_T02. eligible_M52_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T02 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T02_E231_actor_2_4

Binding M52_T02_E231_actor_2_4 additionally requires the exact authenticated actor/event and source row M52_T02. eligible_M52_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T02 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T03_E231_actor_2_5

Binding M52_T03_E231_actor_2_5 additionally requires the exact authenticated actor/event and source row M52_T03. eligible_M52_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T03 = true and self.current_state = "FallbackActive" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T03_E231_actor_2_6

Binding M52_T03_E231_actor_2_6 additionally requires the exact authenticated actor/event and source row M52_T03. eligible_M52_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T03 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T03_E231_actor_2_7

Binding M52_T03_E231_actor_2_7 additionally requires the exact authenticated actor/event and source row M52_T03. eligible_M52_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T03 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T03_E231_actor_2_8

Binding M52_T03_E231_actor_2_8 additionally requires the exact authenticated actor/event and source row M52_T03. eligible_M52_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T03 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T04_E232_actor_1_9

Binding M52_T04_E232_actor_1_9 additionally requires the exact authenticated actor/event and source row M52_T04. eligible_M52_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T04 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T04_E231_actor_1_10

Binding M52_T04_E231_actor_1_10 additionally requires the exact authenticated actor/event and source row M52_T04. eligible_M52_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T04 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T05_E232_actor_1_11

Binding M52_T05_E232_actor_1_11 additionally requires the exact authenticated actor/event and source row M52_T05. eligible_M52_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T05 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T05_E232_actor_1_12

Binding M52_T05_E232_actor_1_12 additionally requires the exact authenticated actor/event and source row M52_T05. eligible_M52_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T05 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T05_E231_actor_1_13

Binding M52_T05_E231_actor_1_13 additionally requires the exact authenticated actor/event and source row M52_T05. eligible_M52_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T05 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T05_E231_actor_1_14

Binding M52_T05_E231_actor_1_14 additionally requires the exact authenticated actor/event and source row M52_T05. eligible_M52_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T05 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T06_E231_actor_1_15

Binding M52_T06_E231_actor_1_15 additionally requires the exact authenticated actor/event and source row M52_T06. eligible_M52_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T06 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T06_E234_actor_1_16

Binding M52_T06_E234_actor_1_16 additionally requires the exact authenticated actor/event and source row M52_T06. eligible_M52_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T06 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T07_E231_actor_1_17

Binding M52_T07_E231_actor_1_17 additionally requires the exact authenticated actor/event and source row M52_T07. eligible_M52_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T07 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T07_E234_actor_1_18

Binding M52_T07_E234_actor_1_18 additionally requires the exact authenticated actor/event and source row M52_T07. eligible_M52_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T07 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T08_E231_actor_1_19

Binding M52_T08_E231_actor_1_19 additionally requires the exact authenticated actor/event and source row M52_T08. eligible_M52_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T08 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T08_E234_actor_1_20

Binding M52_T08_E234_actor_1_20 additionally requires the exact authenticated actor/event and source row M52_T08. eligible_M52_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T08 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T09_E002_actor_3_21

Binding M52_T09_E002_actor_3_21 additionally requires the exact authenticated actor/event and source row M52_T09. eligible_M52_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T09 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T09_E002_actor_3_22

Binding M52_T09_E002_actor_3_22 additionally requires the exact authenticated actor/event and source row M52_T09. eligible_M52_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T09 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T09_E002_actor_3_23

Binding M52_T09_E002_actor_3_23 additionally requires the exact authenticated actor/event and source row M52_T09. eligible_M52_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T09 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T10_E222_actor_1_24

Binding M52_T10_E222_actor_1_24 additionally requires the exact authenticated actor/event and source row M52_T10. eligible_M52_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T10 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_25

Binding M52_T11_E235_actor_2_25 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "NoEvidence" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_26

Binding M52_T11_E235_actor_2_26 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "FallbackActive" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_27

Binding M52_T11_E235_actor_2_27 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_28

Binding M52_T11_E235_actor_2_28 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_29

Binding M52_T11_E235_actor_2_29 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_30

Binding M52_T11_E235_actor_2_30 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T11_E235_actor_2_31

Binding M52_T11_E235_actor_2_31 additionally requires the exact authenticated actor/event and source row M52_T11. eligible_M52_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T11 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T12_E231_actor_2_32

Binding M52_T12_E231_actor_2_32 additionally requires the exact authenticated actor/event and source row M52_T12. eligible_M52_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T12 = true and self.current_state = "ServerBackoff" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T13_E236_actor_3_33

Binding M52_T13_E236_actor_3_33 additionally requires the exact authenticated actor/event and source row M52_T13. eligible_M52_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T13 = true and self.current_state = "ServerBackoff" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_34

Binding M52_T14_E236_actor_3_34 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "NoEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_35

Binding M52_T14_E236_actor_3_35 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "FallbackActive" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_36

Binding M52_T14_E236_actor_3_36 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_37

Binding M52_T14_E236_actor_3_37 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_38

Binding M52_T14_E236_actor_3_38 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_39

Binding M52_T14_E236_actor_3_39 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T14_E236_actor_3_40

Binding M52_T14_E236_actor_3_40 additionally requires the exact authenticated actor/event and source row M52_T14. eligible_M52_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T14 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T15_E232_actor_1_41

Binding M52_T15_E232_actor_1_41 additionally requires the exact authenticated actor/event and source row M52_T15. eligible_M52_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T15 = true and self.current_state = "FallbackActive" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T16_E236_actor_3_42

Binding M52_T16_E236_actor_3_42 additionally requires the exact authenticated actor/event and source row M52_T16. eligible_M52_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T16 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_43

Binding M52_T17_E231_actor_2_43 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "NoEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_44

Binding M52_T17_E231_actor_2_44 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "FallbackActive" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_45

Binding M52_T17_E231_actor_2_45 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_46

Binding M52_T17_E231_actor_2_46 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_47

Binding M52_T17_E231_actor_2_47 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_48

Binding M52_T17_E231_actor_2_48 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_49

Binding M52_T17_E231_actor_2_49 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "ServerBackoff" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T17_E231_actor_2_50

Binding M52_T17_E231_actor_2_50 additionally requires the exact authenticated actor/event and source row M52_T17. eligible_M52_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T17 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_51

Binding M52_T18_E232_actor_1_51 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "NoEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_52

Binding M52_T18_E232_actor_1_52 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "FallbackActive" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_53

Binding M52_T18_E232_actor_1_53 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_54

Binding M52_T18_E232_actor_1_54 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_55

Binding M52_T18_E232_actor_1_55 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_56

Binding M52_T18_E232_actor_1_56 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_57

Binding M52_T18_E232_actor_1_57 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "ServerBackoff" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T18_E232_actor_1_58

Binding M52_T18_E232_actor_1_58 additionally requires the exact authenticated actor/event and source row M52_T18. eligible_M52_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T18 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_59

Binding M52_T19_E231_actor_4_59 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "NoEvidence" and self.resolved_target = "NoEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_60

Binding M52_T19_E231_actor_4_60 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "FallbackActive" and self.resolved_target = "FallbackActive" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_61

Binding M52_T19_E231_actor_4_61 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "FreshServerEvidence" and self.resolved_target = "FreshServerEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_62

Binding M52_T19_E231_actor_4_62 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "BackgroundHeld" and self.resolved_target = "BackgroundHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_63

Binding M52_T19_E231_actor_4_63 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "ServerReserveHeld" and self.resolved_target = "ServerReserveHeld" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_64

Binding M52_T19_E231_actor_4_64 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "ExpiredEvidence" and self.resolved_target = "ExpiredEvidence" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_65

Binding M52_T19_E231_actor_4_65 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "ServerBackoff" and self.resolved_target = "ServerBackoff" and self.expected_revision = self.subject_revision
```

### Qualified_M52_T19_E231_actor_4_66

Binding M52_T19_E231_actor_4_66 additionally requires the exact authenticated actor/event and source row M52_T19. eligible_M52_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M52_T19 = true and self.current_state = "EvidenceInvalid" and self.resolved_target = "EvidenceInvalid" and self.expected_revision = self.subject_revision
```

## Operations

### M52_T01_E222_actor_1_0

Source row M52-T01; event E222; actor Quota gate. Full guard: no usable server evidence for the dimension. Effects: Use the local allocation with a protected operator share. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T01_E222_actor_1_0

### M52_T02_E231_actor_2_1

Source row M52-T02; event E231; actor Provider adapter. Full guard: G52.1. Effects: Store capacity, effective remaining, reset time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T02_E231_actor_2_1

### M52_T02_E231_actor_2_2

Source row M52-T02; event E231; actor Provider adapter. Full guard: G52.1. Effects: Store capacity, effective remaining, reset time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T02_E231_actor_2_2

### M52_T02_E231_actor_2_3

Source row M52-T02; event E231; actor Provider adapter. Full guard: G52.1. Effects: Store capacity, effective remaining, reset time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T02_E231_actor_2_3

### M52_T02_E231_actor_2_4

Source row M52-T02; event E231; actor Provider adapter. Full guard: G52.1. Effects: Store capacity, effective remaining, reset time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T02_E231_actor_2_4

### M52_T03_E231_actor_2_5

Source row M52-T03; event E231; actor Provider adapter. Full guard: G52.1 false and the defect affects safe admission. Effects: Safety refusal with the precise cause. Emission: E233 on the next request. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T03_E231_actor_2_5

### M52_T03_E231_actor_2_6

Source row M52-T03; event E231; actor Provider adapter. Full guard: G52.1 false and the defect affects safe admission. Effects: Safety refusal with the precise cause. Emission: E233 on the next request. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T03_E231_actor_2_6

### M52_T03_E231_actor_2_7

Source row M52-T03; event E231; actor Provider adapter. Full guard: G52.1 false and the defect affects safe admission. Effects: Safety refusal with the precise cause. Emission: E233 on the next request. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T03_E231_actor_2_7

### M52_T03_E231_actor_2_8

Source row M52-T03; event E231; actor Provider adapter. Full guard: G52.1 false and the defect affects safe admission. Effects: Safety refusal with the precise cause. Emission: E233 on the next request. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T03_E231_actor_2_8

### M52_T04_E232_actor_1_9

Source row M52-T04; event E232; actor Quota gate. Full guard: G52.3 false, G52.2 true (usable minus operator reserve is exhausted). Effects: Background requests held; operator requests admitted. Emission: E233 for background callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T04_E232_actor_1_9

### M52_T04_E231_actor_1_10

Source row M52-T04; event E231; actor Quota gate. Full guard: G52.3 false, G52.2 true (usable minus operator reserve is exhausted). Effects: Background requests held; operator requests admitted. Emission: E233 for background callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T04_E231_actor_1_10

### M52_T05_E232_actor_1_11

Source row M52-T05; event E232; actor Quota gate. Full guard: G52.2 false (usable is exhausted). Effects: All callers held. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T05_E232_actor_1_11

### M52_T05_E232_actor_1_12

Source row M52-T05; event E232; actor Quota gate. Full guard: G52.2 false (usable is exhausted). Effects: All callers held. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T05_E232_actor_1_12

### M52_T05_E231_actor_1_13

Source row M52-T05; event E231; actor Quota gate. Full guard: G52.2 false (usable is exhausted). Effects: All callers held. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T05_E231_actor_1_13

### M52_T05_E231_actor_1_14

Source row M52-T05; event E231; actor Quota gate. Full guard: G52.2 false (usable is exhausted). Effects: All callers held. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T05_E231_actor_1_14

### M52_T06_E231_actor_1_15

Source row M52-T06; event E231; actor Quota gate. Full guard: G52.3 true again. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T06_E231_actor_1_15

### M52_T06_E234_actor_1_16

Source row M52-T06; event E234; actor Quota gate. Full guard: G52.3 true again. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T06_E234_actor_1_16

### M52_T07_E231_actor_1_17

Source row M52-T07; event E231; actor Quota gate. Full guard: G52.2 true, G52.3 false. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T07_E231_actor_1_17

### M52_T07_E234_actor_1_18

Source row M52-T07; event E234; actor Quota gate. Full guard: G52.2 true, G52.3 false. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T07_E234_actor_1_18

### M52_T08_E231_actor_1_19

Source row M52-T08; event E231; actor Quota gate. Full guard: G52.3 true. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T08_E231_actor_1_19

### M52_T08_E234_actor_1_20

Source row M52-T08; event E234; actor Quota gate. Full guard: G52.3 true. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T08_E234_actor_1_20

### M52_T09_E002_actor_3_21

Source row M52-T09; event E002; actor Quota clock. Full guard: evidence older than its approved freshness horizon (never past reset; missing approval holds admission). Effects: none. Emission: E002. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T09_E002_actor_3_21

### M52_T09_E002_actor_3_22

Source row M52-T09; event E002; actor Quota clock. Full guard: evidence older than its approved freshness horizon (never past reset; missing approval holds admission). Effects: none. Emission: E002. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T09_E002_actor_3_22

### M52_T09_E002_actor_3_23

Source row M52-T09; event E002; actor Quota clock. Full guard: evidence older than its approved freshness horizon (never past reset; missing approval holds admission). Effects: none. Emission: E002. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T09_E002_actor_3_23

### M52_T10_E222_actor_1_24

Source row M52-T10; event E222; actor Quota gate. Full guard: no new evidence. Effects: Conservative local fallback. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T10_E222_actor_1_24

### M52_T11_E235_actor_2_25

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_25

### M52_T11_E235_actor_2_26

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_26

### M52_T11_E235_actor_2_27

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_27

### M52_T11_E235_actor_2_28

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_28

### M52_T11_E235_actor_2_29

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_29

### M52_T11_E235_actor_2_30

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_30

### M52_T11_E235_actor_2_31

Source row M52-T11; event E235; actor Provider adapter. Full guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error. Effects: Persist reset and next-eligible time; jitter for background recovery. Emission: E233 to applicable callers. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T11_E235_actor_2_31

### M52_T12_E231_actor_2_32

Source row M52-T12; event E231; actor Provider adapter. Full guard: Authenticated original event producer. Effects: Store the evidence; backoff outlives the freshness horizon. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T12_E231_actor_2_32

### M52_T13_E236_actor_3_33

Source row M52-T13; event E236; actor Quota clock. Full guard: recorded backoff expiry or reset passed. Effects: Start a new reset generation; outstanding reservations of the old window settle against it (M53). Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T13_E236_actor_3_33

### M52_T14_E236_actor_3_34

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_34

### M52_T14_E236_actor_3_35

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_35

### M52_T14_E236_actor_3_36

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_36

### M52_T14_E236_actor_3_37

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_37

### M52_T14_E236_actor_3_38

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_38

### M52_T14_E236_actor_3_39

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_39

### M52_T14_E236_actor_3_40

Source row M52-T14; event E236; actor Quota clock. Full guard: provider reset passed. Effects: New reset generation. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T14_E236_actor_3_40

### M52_T15_E232_actor_1_41

Source row M52-T15; event E232; actor Quota gate. Full guard: fallback allowance exhausted. Effects: Hold with `FallbackWindow`; one bounded operator refresh probe may re-establish server evidence if no backoff is known (T1 8.4). Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T15_E232_actor_1_41

### M52_T16_E236_actor_3_42

Source row M52-T16; event E236; actor Quota clock. Full guard: reset passed. Effects: none. Emission: E236. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T16_E236_actor_3_42

### M52_T17_E231_actor_2_43

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_43

### M52_T17_E231_actor_2_44

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_44

### M52_T17_E231_actor_2_45

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_45

### M52_T17_E231_actor_2_46

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_46

### M52_T17_E231_actor_2_47

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_47

### M52_T17_E231_actor_2_48

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_48

### M52_T17_E231_actor_2_49

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_49

### M52_T17_E231_actor_2_50

Source row M52-T17; event E231; actor Provider adapter. Full guard: out-of-order response. Effects: Ignore for state; keep for the request record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T17_E231_actor_2_50

### M52_T18_E232_actor_1_51

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_51

### M52_T18_E232_actor_1_52

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_52

### M52_T18_E232_actor_1_53

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_53

### M52_T18_E232_actor_1_54

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_54

### M52_T18_E232_actor_1_55

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_55

### M52_T18_E232_actor_1_56

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_56

### M52_T18_E232_actor_1_57

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_57

### M52_T18_E232_actor_1_58

Source row M52-T18; event E232; actor Quota gate. Full guard: approved reserve/horizon/fallback policy missing, unknown or stale. Effects: Hold caller; no reservation or provider request; name policy owner. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T18_E232_actor_1_58

### M52_T19_E231_actor_4_59

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_59

### M52_T19_E231_actor_4_60

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_60

### M52_T19_E231_actor_4_61

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_61

### M52_T19_E231_actor_4_62

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_62

### M52_T19_E231_actor_4_63

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_63

### M52_T19_E231_actor_4_64

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_64

### M52_T19_E231_actor_4_65

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_65

### M52_T19_E231_actor_4_66

Source row M52-T19; event E231; actor Quota recovery. Full guard: stored pool and reset generation match authoritative evidence. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M52_T19_E231_actor_4_66

## States

| State | Description |
|---|---|
| NoEvidence | Initial. Meaning and obligations defined by Transition decisions. |
| FallbackActive | Meaning and obligations defined by Transition decisions. |
| FreshServerEvidence | Meaning and obligations defined by Transition decisions. |
| BackgroundHeld | Meaning and obligations defined by Transition decisions. |
| ServerReserveHeld | Meaning and obligations defined by Transition decisions. |
| ExpiredEvidence | Meaning and obligations defined by Transition decisions. |
| ServerBackoff | Meaning and obligations defined by Transition decisions. |
| EvidenceInvalid | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| NoEvidence | FallbackActive | M52_T01_E222_actor_1_0 | Qualified_M52_T01_E222_actor_1_0 | |
| NoEvidence | FreshServerEvidence | M52_T02_E231_actor_2_1 | Qualified_M52_T02_E231_actor_2_1 | |
| FallbackActive | FreshServerEvidence | M52_T02_E231_actor_2_2 | Qualified_M52_T02_E231_actor_2_2 | |
| ExpiredEvidence | FreshServerEvidence | M52_T02_E231_actor_2_3 | Qualified_M52_T02_E231_actor_2_3 | |
| EvidenceInvalid | FreshServerEvidence | M52_T02_E231_actor_2_4 | Qualified_M52_T02_E231_actor_2_4 | |
| FallbackActive | EvidenceInvalid | M52_T03_E231_actor_2_5 | Qualified_M52_T03_E231_actor_2_5 | |
| FreshServerEvidence | EvidenceInvalid | M52_T03_E231_actor_2_6 | Qualified_M52_T03_E231_actor_2_6 | |
| BackgroundHeld | EvidenceInvalid | M52_T03_E231_actor_2_7 | Qualified_M52_T03_E231_actor_2_7 | |
| ServerReserveHeld | EvidenceInvalid | M52_T03_E231_actor_2_8 | Qualified_M52_T03_E231_actor_2_8 | |
| FreshServerEvidence | BackgroundHeld | M52_T04_E232_actor_1_9 | Qualified_M52_T04_E232_actor_1_9 | |
| FreshServerEvidence | BackgroundHeld | M52_T04_E231_actor_1_10 | Qualified_M52_T04_E231_actor_1_10 | |
| FreshServerEvidence | ServerReserveHeld | M52_T05_E232_actor_1_11 | Qualified_M52_T05_E232_actor_1_11 | |
| BackgroundHeld | ServerReserveHeld | M52_T05_E232_actor_1_12 | Qualified_M52_T05_E232_actor_1_12 | |
| FreshServerEvidence | ServerReserveHeld | M52_T05_E231_actor_1_13 | Qualified_M52_T05_E231_actor_1_13 | |
| BackgroundHeld | ServerReserveHeld | M52_T05_E231_actor_1_14 | Qualified_M52_T05_E231_actor_1_14 | |
| BackgroundHeld | FreshServerEvidence | M52_T06_E231_actor_1_15 | Qualified_M52_T06_E231_actor_1_15 | |
| BackgroundHeld | FreshServerEvidence | M52_T06_E234_actor_1_16 | Qualified_M52_T06_E234_actor_1_16 | |
| ServerReserveHeld | BackgroundHeld | M52_T07_E231_actor_1_17 | Qualified_M52_T07_E231_actor_1_17 | |
| ServerReserveHeld | BackgroundHeld | M52_T07_E234_actor_1_18 | Qualified_M52_T07_E234_actor_1_18 | |
| ServerReserveHeld | FreshServerEvidence | M52_T08_E231_actor_1_19 | Qualified_M52_T08_E231_actor_1_19 | |
| ServerReserveHeld | FreshServerEvidence | M52_T08_E234_actor_1_20 | Qualified_M52_T08_E234_actor_1_20 | |
| FreshServerEvidence | ExpiredEvidence | M52_T09_E002_actor_3_21 | Qualified_M52_T09_E002_actor_3_21 | |
| BackgroundHeld | ExpiredEvidence | M52_T09_E002_actor_3_22 | Qualified_M52_T09_E002_actor_3_22 | |
| ServerReserveHeld | ExpiredEvidence | M52_T09_E002_actor_3_23 | Qualified_M52_T09_E002_actor_3_23 | |
| ExpiredEvidence | FallbackActive | M52_T10_E222_actor_1_24 | Qualified_M52_T10_E222_actor_1_24 | |
| NoEvidence | ServerBackoff | M52_T11_E235_actor_2_25 | Qualified_M52_T11_E235_actor_2_25 | |
| FallbackActive | ServerBackoff | M52_T11_E235_actor_2_26 | Qualified_M52_T11_E235_actor_2_26 | |
| FreshServerEvidence | ServerBackoff | M52_T11_E235_actor_2_27 | Qualified_M52_T11_E235_actor_2_27 | |
| BackgroundHeld | ServerBackoff | M52_T11_E235_actor_2_28 | Qualified_M52_T11_E235_actor_2_28 | |
| ServerReserveHeld | ServerBackoff | M52_T11_E235_actor_2_29 | Qualified_M52_T11_E235_actor_2_29 | |
| ExpiredEvidence | ServerBackoff | M52_T11_E235_actor_2_30 | Qualified_M52_T11_E235_actor_2_30 | |
| EvidenceInvalid | ServerBackoff | M52_T11_E235_actor_2_31 | Qualified_M52_T11_E235_actor_2_31 | |
| ServerBackoff | ServerBackoff | M52_T12_E231_actor_2_32 | Qualified_M52_T12_E231_actor_2_32 | |
| ServerBackoff | NoEvidence | M52_T13_E236_actor_3_33 | Qualified_M52_T13_E236_actor_3_33 | |
| NoEvidence | NoEvidence | M52_T14_E236_actor_3_34 | Qualified_M52_T14_E236_actor_3_34 | |
| FallbackActive | NoEvidence | M52_T14_E236_actor_3_35 | Qualified_M52_T14_E236_actor_3_35 | |
| FreshServerEvidence | NoEvidence | M52_T14_E236_actor_3_36 | Qualified_M52_T14_E236_actor_3_36 | |
| BackgroundHeld | NoEvidence | M52_T14_E236_actor_3_37 | Qualified_M52_T14_E236_actor_3_37 | |
| ServerReserveHeld | NoEvidence | M52_T14_E236_actor_3_38 | Qualified_M52_T14_E236_actor_3_38 | |
| ExpiredEvidence | NoEvidence | M52_T14_E236_actor_3_39 | Qualified_M52_T14_E236_actor_3_39 | |
| EvidenceInvalid | NoEvidence | M52_T14_E236_actor_3_40 | Qualified_M52_T14_E236_actor_3_40 | |
| FallbackActive | FallbackActive | M52_T15_E232_actor_1_41 | Qualified_M52_T15_E232_actor_1_41 | |
| EvidenceInvalid | NoEvidence | M52_T16_E236_actor_3_42 | Qualified_M52_T16_E236_actor_3_42 | |
| NoEvidence | NoEvidence | M52_T17_E231_actor_2_43 | Qualified_M52_T17_E231_actor_2_43 | |
| FallbackActive | FallbackActive | M52_T17_E231_actor_2_44 | Qualified_M52_T17_E231_actor_2_44 | |
| FreshServerEvidence | FreshServerEvidence | M52_T17_E231_actor_2_45 | Qualified_M52_T17_E231_actor_2_45 | |
| BackgroundHeld | BackgroundHeld | M52_T17_E231_actor_2_46 | Qualified_M52_T17_E231_actor_2_46 | |
| ServerReserveHeld | ServerReserveHeld | M52_T17_E231_actor_2_47 | Qualified_M52_T17_E231_actor_2_47 | |
| ExpiredEvidence | ExpiredEvidence | M52_T17_E231_actor_2_48 | Qualified_M52_T17_E231_actor_2_48 | |
| ServerBackoff | ServerBackoff | M52_T17_E231_actor_2_49 | Qualified_M52_T17_E231_actor_2_49 | |
| EvidenceInvalid | EvidenceInvalid | M52_T17_E231_actor_2_50 | Qualified_M52_T17_E231_actor_2_50 | |
| NoEvidence | NoEvidence | M52_T18_E232_actor_1_51 | Qualified_M52_T18_E232_actor_1_51 | |
| FallbackActive | FallbackActive | M52_T18_E232_actor_1_52 | Qualified_M52_T18_E232_actor_1_52 | |
| FreshServerEvidence | FreshServerEvidence | M52_T18_E232_actor_1_53 | Qualified_M52_T18_E232_actor_1_53 | |
| BackgroundHeld | BackgroundHeld | M52_T18_E232_actor_1_54 | Qualified_M52_T18_E232_actor_1_54 | |
| ServerReserveHeld | ServerReserveHeld | M52_T18_E232_actor_1_55 | Qualified_M52_T18_E232_actor_1_55 | |
| ExpiredEvidence | ExpiredEvidence | M52_T18_E232_actor_1_56 | Qualified_M52_T18_E232_actor_1_56 | |
| ServerBackoff | ServerBackoff | M52_T18_E232_actor_1_57 | Qualified_M52_T18_E232_actor_1_57 | |
| EvidenceInvalid | EvidenceInvalid | M52_T18_E232_actor_1_58 | Qualified_M52_T18_E232_actor_1_58 | |
| NoEvidence | NoEvidence | M52_T19_E231_actor_4_59 | Qualified_M52_T19_E231_actor_4_59 | |
| FallbackActive | FallbackActive | M52_T19_E231_actor_4_60 | Qualified_M52_T19_E231_actor_4_60 | |
| FreshServerEvidence | FreshServerEvidence | M52_T19_E231_actor_4_61 | Qualified_M52_T19_E231_actor_4_61 | |
| BackgroundHeld | BackgroundHeld | M52_T19_E231_actor_4_62 | Qualified_M52_T19_E231_actor_4_62 | |
| ServerReserveHeld | ServerReserveHeld | M52_T19_E231_actor_4_63 | Qualified_M52_T19_E231_actor_4_63 | |
| ExpiredEvidence | ExpiredEvidence | M52_T19_E231_actor_4_64 | Qualified_M52_T19_E231_actor_4_64 | |
| ServerBackoff | ServerBackoff | M52_T19_E231_actor_4_65 | Qualified_M52_T19_E231_actor_4_65 | |
| EvidenceInvalid | EvidenceInvalid | M52_T19_E231_actor_4_66 | Qualified_M52_T19_E231_actor_4_66 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082 uses the ordinary SQLite ledger for Board source reads. D083 and D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 19 source decision rows, 8 states and 67 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Quota gate; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Provider adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Quota clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Quota recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
