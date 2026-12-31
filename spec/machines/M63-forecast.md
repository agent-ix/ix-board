---
id: M63
title: "Forecast"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E240
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E241
  - type: consumes
    target: ix://agent-ix/ix-board/E257
  - type: consumes
    target: ix://agent-ix/ix-board/E258
  - type: consumes
    target: ix://agent-ix/ix-board/E259
  - type: consumes
    target: ix://agent-ix/ix-board/E480
  - type: consumes
    target: ix://agent-ix/ix-board/E481
  - type: consumes
    target: ix://agent-ix/ix-board/M63-internal
  - type: raises
    target: ix://agent-ix/dev-team/E003
  - type: raises
    target: ix://agent-ix/dev-team/E211
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M63-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Issued",
  "terminal_states": [
    "Matured",
    "Voided"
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
    }
  ],
  "transitions": [
    {
      "id": "M63_T01_E257_actor_1_0",
      "operation": "M63_T01_E257_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E257",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T02_E257_actor_1_1",
      "operation": "M63_T02_E257_actor_1_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E257",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T03_E480_actor_2_2",
      "operation": "M63_T03_E480_actor_2_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T04_E480_actor_2_3",
      "operation": "M63_T04_E480_actor_2_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T05_E258_actor_2_4",
      "operation": "M63_T05_E258_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T06_E258_actor_2_5",
      "operation": "M63_T06_E258_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T07_E259_actor_1_6",
      "operation": "M63_T07_E259_actor_1_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T08_E259_actor_1_7",
      "operation": "M63_T08_E259_actor_1_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T09_E480_actor_2_8",
      "operation": "M63_T09_E480_actor_2_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T09_E480_actor_2_9",
      "operation": "M63_T09_E480_actor_2_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T09_E258_actor_2_10",
      "operation": "M63_T09_E258_actor_2_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T09_E258_actor_2_11",
      "operation": "M63_T09_E258_actor_2_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T10_E480_actor_2_12",
      "operation": "M63_T10_E480_actor_2_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T10_E480_actor_2_13",
      "operation": "M63_T10_E480_actor_2_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T10_E258_actor_2_14",
      "operation": "M63_T10_E258_actor_2_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T10_E258_actor_2_15",
      "operation": "M63_T10_E258_actor_2_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T11_E259_actor_1_16",
      "operation": "M63_T11_E259_actor_1_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T11_E259_actor_1_17",
      "operation": "M63_T11_E259_actor_1_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T12_E481_actor_3_18",
      "operation": "M63_T12_E481_actor_3_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E481",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T12_E481_actor_3_19",
      "operation": "M63_T12_E481_actor_3_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E481",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T13_E257_actor_1_20",
      "operation": "M63_T13_E257_actor_1_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E257",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T13_E257_actor_1_21",
      "operation": "M63_T13_E257_actor_1_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E257",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T14_M63_internal_actor_4_22",
      "operation": "M63_T14_M63_internal_actor_4_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M63-internal",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M63_T14_M63_internal_actor_4_23",
      "operation": "M63_T14_M63_internal_actor_4_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M63-internal",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M63_T14_M63_internal_actor_4_24",
      "operation": "M63_T14_M63_internal_actor_4_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M63-internal",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M63_T14_M63_internal_actor_4_25",
      "operation": "M63_T14_M63_internal_actor_4_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M63-internal",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E480_actor_4_26",
      "operation": "M63_T15_E480_actor_4_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E480_actor_4_27",
      "operation": "M63_T15_E480_actor_4_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E258_actor_4_28",
      "operation": "M63_T15_E258_actor_4_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E258_actor_4_29",
      "operation": "M63_T15_E258_actor_4_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E258",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E259_actor_4_30",
      "operation": "M63_T15_E259_actor_4_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E259_actor_4_31",
      "operation": "M63_T15_E259_actor_4_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E259",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E481_actor_4_32",
      "operation": "M63_T15_E481_actor_4_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E481",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T15_E481_actor_4_33",
      "operation": "M63_T15_E481_actor_4_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E481",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T16_E241_actor_5_34",
      "operation": "M63_T16_E241_actor_5_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E241",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E211"
      ]
    },
    {
      "id": "M63_T16_E241_actor_5_35",
      "operation": "M63_T16_E241_actor_5_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E241",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E211"
      ]
    },
    {
      "id": "M63_T16_E241_actor_5_36",
      "operation": "M63_T16_E241_actor_5_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E241",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E211"
      ]
    },
    {
      "id": "M63_T16_E241_actor_5_37",
      "operation": "M63_T16_E241_actor_5_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E241",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E211"
      ]
    },
    {
      "id": "M63_T17_E480_actor_2_38",
      "operation": "M63_T17_E480_actor_2_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T17_E480_actor_2_39",
      "operation": "M63_T17_E480_actor_2_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T18_E228_actor_6_40",
      "operation": "M63_T18_E228_actor_6_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T18_E228_actor_6_41",
      "operation": "M63_T18_E228_actor_6_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T19_E480_actor_2_42",
      "operation": "M63_T19_E480_actor_2_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T19_E480_actor_2_43",
      "operation": "M63_T19_E480_actor_2_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M63_T20_E480_actor_2_44",
      "operation": "M63_T20_E480_actor_2_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M63_T20_E480_actor_2_45",
      "operation": "M63_T20_E480_actor_2_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E480",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M63-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M63_T01_E257_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T02_E257_actor_1_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T03_E480_actor_2_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T04_E480_actor_2_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T05_E258_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T06_E258_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T07_E259_actor_1_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T08_E259_actor_1_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T09_E480_actor_2_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T09_E480_actor_2_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T09_E258_actor_2_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T09_E258_actor_2_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T10_E480_actor_2_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T10_E480_actor_2_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T10_E258_actor_2_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T10_E258_actor_2_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T11_E259_actor_1_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T11_E259_actor_1_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T12_E481_actor_3_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T12_E481_actor_3_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T13_E257_actor_1_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T13_E257_actor_1_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T14_M63_internal_actor_4_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T14_M63_internal_actor_4_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T14_M63_internal_actor_4_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T14_M63_internal_actor_4_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E480_actor_4_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E480_actor_4_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E258_actor_4_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E258_actor_4_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E259_actor_4_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E259_actor_4_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E481_actor_4_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T15_E481_actor_4_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T16_E241_actor_5_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T16_E241_actor_5_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T16_E241_actor_5_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T16_E241_actor_5_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T17_E480_actor_2_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T17_E480_actor_2_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T18_E228_actor_6_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T18_E228_actor_6_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T19_E480_actor_2_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T19_E480_actor_2_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T20_E480_actor_2_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M63_T20_E480_actor_2_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M63-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "horizon",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E257",
      "expires_as": "ix://agent-ix/ix-board/E481",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E258",
        "ix://agent-ix/ix-board/E259"
      ]
    }
  ]
}
---
# M63. Forecast

New SPEC for SWM-1619. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

## Header

- Owner: Board factory analysis. Normative business definition: this repository artifact.
- Subject: one issued forecast of a plan, or one operation forecast (same machine, a `kind` field tells them apart). Identity: `forecast_id` issued by the Board forecast controller; it pins the exact declared population/source/profile revision, including the plan revision only for a plan-backed profile.
- Spec home: `ix-board/spec/machines/forecast/`.
- Initial state: Issued (the record is created by E257).
- Terminal states: Matured, Voided.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Issued: E257 forecast.issued
    Issued --> PartlyMatured: E480 item ended, some remain
    PartlyMatured --> PartlyMatured: E480 item ended, some remain
    Issued --> Matured: E258 all items ended
    PartlyMatured --> Matured: E258 all items ended
    Issued --> Voided: E259 voided
    PartlyMatured --> Voided: E259 voided
    Matured --> [*]
    Voided --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M63-T01 | (none) | E257 `forecast.issued` | Board forecast controller | G63-1, G63-2, G63-3 | Issued | Write the forecast record with its population, ranges, baseline and exact declared population/source/profile revision (plan revision only for a plan-backed profile); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T02 | (none) | E257 | Board forecast controller | G63-1 or G63-2 or G63-3 false | (none) | Refuse; record the refusal and the false guard | none |
| M63-T03 | Issued | E480 `forecast.item_ended` | Board outcome observer | G63-4, G63-5, G63-9; receipt_class = new_delivered | PartlyMatured | Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T04 | PartlyMatured | E480 | Board outcome observer | G63-4, G63-5, G63-9; receipt_class = new_delivered | PartlyMatured | Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T05 | Issued | E258 `forecast.matured` | Board outcome observer | G63-4, G63-6, G63-7 | Matured | Store actual outcomes; mark the forecast ready for scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T06 | PartlyMatured | E258 | Board outcome observer | G63-4, G63-6, G63-7 | Matured | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T07 | Issued | E259 `forecast.voided` | Board forecast controller | G63-8 | Voided | Store the voiding evidence; exclude the forecast from scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T08 | PartlyMatured | E259 | Board forecast controller | G63-8 | Voided | Same; the items that already ended keep their recorded actuals; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T09 | Issued, PartlyMatured | E480 or E258 | Board outcome observer | G63-4 false (item not in the population) | same | Refuse; record a conflict | E003 |
| M63-T10 | Issued, PartlyMatured | E480 or E258 | Board outcome observer | G63-5 or G63-7 unknown (final state not verified, journal gap) | same | No move; record the missing fact and its owner | none |
| M63-T11 | Issued, PartlyMatured | E259 | Board forecast controller | G63-8 false or unknown | same | Refuse; record why | none |
| M63-T12 | Issued, PartlyMatured | E481 `forecast.horizon_elapsed` | Board forecast clock | none | same | No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast | none |
| M63-T13 | Issued, PartlyMatured | E257 with the same `forecast_id` and different content | Board forecast controller | none | same | Refuse. An issued forecast is never changed; a re-plan issues a new forecast | E003 |
| M63-T14 | any | any event already processed | Authenticated original event producer | duplicate `event_id` | same | None | none |
| M63-T15 | Matured, Voided | E480, E258, E259, E481 | Authenticated original event producer | none | same | Refuse the move; keep the event as late evidence | none |
| M63-T16 | any | E241 `journal.replay_completed` | Board factory journal | replayed state equals stored state | same | None. If it differs, open a divergence (M32) and keep the stored state until reconciled | E211 on difference |

| M63-T17 | Issued, PartlyMatured | E480 cancelled item | Board outcome observer | G63-4, G63-5, G63-9; receipt_class = new_cancelled | PartlyMatured | Insert cancelled outcome under the same per-item key; derive ended count from set; exclude cancelled item from scoring; no duplicate increment; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M63-T18 | Issued, PartlyMatured | E228 interrupted observer | Forecast recovery | observer run ended | same | Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G63-1 stable population | The forecast names at least one immutable issuer-qualified item in population_binding; each resolves its exact declared source/task-kind definition and revision, owning case/revision and compatible forecast lifecycle/evidence profile. A plan-backed profile additionally pins its actual committed plan revision; a non-ticket case needs no synthetic tracker identity | Declared population owner/case authority and current kind/profile readback; M04 committed plan only for a plan-backed profile | Refuse issue |
| G63-2 horizon identified | A horizon and a range or typed missing-evidence decision exist for every item. On a plan-backed profile, use the FR-098 edge decisions from the exact pinned plan and baseline evidence cut. Place uniquely schedulable work after its open producers and release evidence. Emit no item estimate when the required condition has no producing task or cannot be qualified; retain the typed edge and missing evidence | The baseline, FR-098 evaluation and forecast payload | Refuse issue |
| G63-3 baseline present | The history the range was computed from is referenced | Factory journal interval | Refuse issue |
| G63-4 item belongs | The item is in the forecast's population | Forecast record | No move, conflict |
| G63-5 final state verified | The item's declared case owner proves a terminal state by its original committed move at the pinned kind/case/profile revisions. M06 Change and M43 Batch are existing profiles, not the universe of case kinds | Original move and qualified lifecycle/terminal-state mapping from the actual declared case owner in the journal; M06/M43 only where that profile applies | No move |
| G63-6 all ended | outcome_set keys equal the entire immutable population, each with one verified terminal receipt; items_ended is the set cardinality, not an incremented event count | Frozen population_binding plus outcome_set and each actual case owner's original qualifying terminal receipt | No maturity/scoring |
| G63-7 outcome coverage | An actual finish is stored for every item that ended by delivery | Journal | No move |
| G63-8 voiding condition | Every item has its actual case owner's qualified cancellation receipt, or the pinned population/source revision has a supersession explicitly declared as voiding by this forecast's immutable profile; plan supersession applies only to its plan-backed profile | Actual declared source/case-owner records, with M04/M06 as existing plan/Change profiles | Refuse |

Normative guard on every move: `items_ended <= items`.

| G63-9 unique item outcome | This population item has no terminal receipt yet and classification is exactly new_delivered or new_cancelled; occupied keys never satisfy insertion eligibility. An exact repeat belongs only to T19 and a conflicting occupied key only to T20 | Issuer-qualified item and terminal process-move identity | No insertion, count or maturity |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Forecast horizon | Board forecast controller | E481. No state change |

## Behavioral invariants

1. An issued forecast's population, ranges and baseline never change.
2. `items_ended <= items`.
3. A forecast is scored only from Matured; a Voided forecast is never scored.
4. The state equals the fold of the journal events for that `forecast_id`.

## Existing code

| Existing | Disposition |
|---|---|
| kb `Forecast lifecycle` operations `item_ended`, `all_ended`, `void` | Kept: T03/T04, T05/T06, T07/T08 |
| Board fold producing `factory.forecast_voided`, and `plan.moved` final as the item-ended source (audit 01 row Forecast) | Kept as producers; named E259 and E480/E258 here. Old kinds stay in the versioned decoder (T3 6.14 item 7) |
| Forecast, score, goals, compare (audit 02) | Kept as calculations over Matured forecasts. Scoring is not a state |
| Audit finding "no actor, command or stop owner" | Changed: issue is by the Board forecast controller on E029 `plan.committed` or E031 `plan.revised`, or on the coordinator's weekly round; see open point 1 |

## Checks

- Reachable: Issued (T01); PartlyMatured (T03); Matured (T05 or T03 then T06); Voided (T07 or T08).
- Exits: Issued has T03, T05, T07; PartlyMatured has T04, T06, T08.
- T3 events E257, E258, E259 all used.
- Missing from the catalogue: an event for one item ending (E480) and the horizon clock (E481).

## Changes to T3's register

None to states. Two events added.



## Authority dispositions

D099: every E029 plan.committed/E031 plan.revised initiates one forecast keyed by program, committed plan revision and forecast kind. A repeated trigger returns the same immutable issue. D100: partial cancellation marks only those items ended/cancelled and excludes them from scoring; it does not void the remaining forecast. Void requires all cancelled or the declared supersession condition. The model here is normative; KB descriptions do not supply guards.

## Input and output closure

Catalogue events named in rows: E003, E211, E228, E240, E241, E257, E258, E259, E480, E481. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| forecast | String | 0..1 |  |
| forecast_kind | String | 0..1 |  |
| plan_revision | String | 0..1 |  |
| population | String | 0..1 |  |
| population_binding | JsonObject | 0..1 | |
| population_binding_current | Boolean | 1..1 | |
| baseline_reference | String | 0..1 |  |
| horizon | Timestamp | 0..1 |  |
| ranges | JsonObject | 0..1 |  |
| ended_items | JsonObject | 0..1 |  |
| cancelled_items | JsonObject | 0..1 |  |
| items | Integer | 0..1 | min: 0 |
| items_ended | Integer | 0..1 | min: 0 |
| eligible_M63_T01 | Boolean | 1..1 | |
| eligible_M63_T02 | Boolean | 1..1 | |
| eligible_M63_T03 | Boolean | 1..1 | |
| eligible_M63_T04 | Boolean | 1..1 | |
| eligible_M63_T05 | Boolean | 1..1 | |
| eligible_M63_T06 | Boolean | 1..1 | |
| eligible_M63_T07 | Boolean | 1..1 | |
| eligible_M63_T08 | Boolean | 1..1 | |
| eligible_M63_T09 | Boolean | 1..1 | |
| eligible_M63_T10 | Boolean | 1..1 | |
| eligible_M63_T11 | Boolean | 1..1 | |
| eligible_M63_T12 | Boolean | 1..1 | |
| eligible_M63_T13 | Boolean | 1..1 | |
| eligible_M63_T14 | Boolean | 1..1 | |
| eligible_M63_T15 | Boolean | 1..1 | |
| eligible_M63_T16 | Boolean | 1..1 | |
| eligible_M63_T17 | Boolean | 1..1 | |
| eligible_M63_T18 | Boolean | 1..1 | |
| eligible_M63_T19 | Boolean | 1..1 | |
| eligible_M63_T20 | Boolean | 1..1 | |
| receipt_class | String | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M63_T01_E257_actor_1_0

Binding M63_T01_E257_actor_1_0 additionally requires the exact authenticated actor/event and source row M63_T01. eligible_M63_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T01 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T02_E257_actor_1_1

Binding M63_T02_E257_actor_1_1 additionally requires the exact authenticated actor/event and source row M63_T02. eligible_M63_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T02 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T03_E480_actor_2_2

Binding M63_T03_E480_actor_2_2 additionally requires the exact authenticated actor/event and source row M63_T03. eligible_M63_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "new_delivered" and self.eligible_M63_T03 = true and self.current_state = "Issued" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T04_E480_actor_2_3

Binding M63_T04_E480_actor_2_3 additionally requires the exact authenticated actor/event and source row M63_T04. eligible_M63_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "new_delivered" and self.eligible_M63_T04 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T05_E258_actor_2_4

Binding M63_T05_E258_actor_2_4 additionally requires the exact authenticated actor/event and source row M63_T05. eligible_M63_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T05 = true and self.current_state = "Issued" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T06_E258_actor_2_5

Binding M63_T06_E258_actor_2_5 additionally requires the exact authenticated actor/event and source row M63_T06. eligible_M63_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T06 = true and self.current_state = "PartlyMatured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T07_E259_actor_1_6

Binding M63_T07_E259_actor_1_6 additionally requires the exact authenticated actor/event and source row M63_T07. eligible_M63_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T07 = true and self.current_state = "Issued" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T08_E259_actor_1_7

Binding M63_T08_E259_actor_1_7 additionally requires the exact authenticated actor/event and source row M63_T08. eligible_M63_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T08 = true and self.current_state = "PartlyMatured" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T09_E480_actor_2_8

Binding M63_T09_E480_actor_2_8 additionally requires the exact authenticated actor/event and source row M63_T09. eligible_M63_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T09 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T09_E480_actor_2_9

Binding M63_T09_E480_actor_2_9 additionally requires the exact authenticated actor/event and source row M63_T09. eligible_M63_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T09 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T09_E258_actor_2_10

Binding M63_T09_E258_actor_2_10 additionally requires the exact authenticated actor/event and source row M63_T09. eligible_M63_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T09 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T09_E258_actor_2_11

Binding M63_T09_E258_actor_2_11 additionally requires the exact authenticated actor/event and source row M63_T09. eligible_M63_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T09 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T10_E480_actor_2_12

Binding M63_T10_E480_actor_2_12 additionally requires the exact authenticated actor/event and source row M63_T10. eligible_M63_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T10 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T10_E480_actor_2_13

Binding M63_T10_E480_actor_2_13 additionally requires the exact authenticated actor/event and source row M63_T10. eligible_M63_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T10 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T10_E258_actor_2_14

Binding M63_T10_E258_actor_2_14 additionally requires the exact authenticated actor/event and source row M63_T10. eligible_M63_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T10 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T10_E258_actor_2_15

Binding M63_T10_E258_actor_2_15 additionally requires the exact authenticated actor/event and source row M63_T10. eligible_M63_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T10 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T11_E259_actor_1_16

Binding M63_T11_E259_actor_1_16 additionally requires the exact authenticated actor/event and source row M63_T11. eligible_M63_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T11 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T11_E259_actor_1_17

Binding M63_T11_E259_actor_1_17 additionally requires the exact authenticated actor/event and source row M63_T11. eligible_M63_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T11 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T12_E481_actor_3_18

Binding M63_T12_E481_actor_3_18 additionally requires the exact authenticated actor/event and source row M63_T12. eligible_M63_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T12 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T12_E481_actor_3_19

Binding M63_T12_E481_actor_3_19 additionally requires the exact authenticated actor/event and source row M63_T12. eligible_M63_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T12 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T13_E257_actor_1_20

Binding M63_T13_E257_actor_1_20 additionally requires the exact authenticated actor/event and source row M63_T13. eligible_M63_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T13 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T13_E257_actor_1_21

Binding M63_T13_E257_actor_1_21 additionally requires the exact authenticated actor/event and source row M63_T13. eligible_M63_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T13 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T14_M63_internal_actor_4_22

Binding M63_T14_M63_internal_actor_4_22 additionally requires the exact authenticated actor/event and source row M63_T14. eligible_M63_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T14 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T14_M63_internal_actor_4_23

Binding M63_T14_M63_internal_actor_4_23 additionally requires the exact authenticated actor/event and source row M63_T14. eligible_M63_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T14 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T14_M63_internal_actor_4_24

Binding M63_T14_M63_internal_actor_4_24 additionally requires the exact authenticated actor/event and source row M63_T14. eligible_M63_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T14 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T14_M63_internal_actor_4_25

Binding M63_T14_M63_internal_actor_4_25 additionally requires the exact authenticated actor/event and source row M63_T14. eligible_M63_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T14 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E480_actor_4_26

Binding M63_T15_E480_actor_4_26 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E480_actor_4_27

Binding M63_T15_E480_actor_4_27 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E258_actor_4_28

Binding M63_T15_E258_actor_4_28 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E258_actor_4_29

Binding M63_T15_E258_actor_4_29 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E259_actor_4_30

Binding M63_T15_E259_actor_4_30 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E259_actor_4_31

Binding M63_T15_E259_actor_4_31 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E481_actor_4_32

Binding M63_T15_E481_actor_4_32 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T15_E481_actor_4_33

Binding M63_T15_E481_actor_4_33 additionally requires the exact authenticated actor/event and source row M63_T15. eligible_M63_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T15 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T16_E241_actor_5_34

Binding M63_T16_E241_actor_5_34 additionally requires the exact authenticated actor/event and source row M63_T16. eligible_M63_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T16 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T16_E241_actor_5_35

Binding M63_T16_E241_actor_5_35 additionally requires the exact authenticated actor/event and source row M63_T16. eligible_M63_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T16 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T16_E241_actor_5_36

Binding M63_T16_E241_actor_5_36 additionally requires the exact authenticated actor/event and source row M63_T16. eligible_M63_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T16 = true and self.current_state = "Matured" and self.resolved_target = "Matured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T16_E241_actor_5_37

Binding M63_T16_E241_actor_5_37 additionally requires the exact authenticated actor/event and source row M63_T16. eligible_M63_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T16 = true and self.current_state = "Voided" and self.resolved_target = "Voided" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T17_E480_actor_2_38

Binding M63_T17_E480_actor_2_38 additionally requires the exact authenticated actor/event and source row M63_T17. eligible_M63_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "new_cancelled" and self.eligible_M63_T17 = true and self.current_state = "Issued" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T17_E480_actor_2_39

Binding M63_T17_E480_actor_2_39 additionally requires the exact authenticated actor/event and source row M63_T17. eligible_M63_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "new_cancelled" and self.eligible_M63_T17 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T18_E228_actor_6_40

Binding M63_T18_E228_actor_6_40 additionally requires the exact authenticated actor/event and source row M63_T18. eligible_M63_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T18 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T18_E228_actor_6_41

Binding M63_T18_E228_actor_6_41 additionally requires the exact authenticated actor/event and source row M63_T18. eligible_M63_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M63_T18 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T19_E480_actor_2_42

Binding M63_T19_E480_actor_2_42 additionally requires the exact authenticated actor/event and source row M63_T19. eligible_M63_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "exact_repeat" and self.eligible_M63_T19 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T19_E480_actor_2_43

Binding M63_T19_E480_actor_2_43 additionally requires the exact authenticated actor/event and source row M63_T19. eligible_M63_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "exact_repeat" and self.eligible_M63_T19 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T20_E480_actor_2_44

Binding M63_T20_E480_actor_2_44 additionally requires the exact authenticated actor/event and source row M63_T20. eligible_M63_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "conflict" and self.eligible_M63_T20 = true and self.current_state = "Issued" and self.resolved_target = "Issued" and self.expected_revision = self.subject_revision
```

### Qualified_M63_T20_E480_actor_2_45

Binding M63_T20_E480_actor_2_45 additionally requires the exact authenticated actor/event and source row M63_T20. eligible_M63_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.population_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.receipt_class = "conflict" and self.eligible_M63_T20 = true and self.current_state = "PartlyMatured" and self.resolved_target = "PartlyMatured" and self.expected_revision = self.subject_revision
```

## Operations

### M63_T01_E257_actor_1_0

Source row M63-T01; event E257; actor Board forecast controller. Full guard: G63-1, G63-2, G63-3. Effects: Write the forecast record with its population, ranges, baseline and exact declared population/source/profile revision (plan revision only for a plan-backed profile); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T01_E257_actor_1_0

### M63_T02_E257_actor_1_1

Source row M63-T02; event E257; actor Board forecast controller. Full guard: G63-1 or G63-2 or G63-3 false. Effects: Refuse; record the refusal and the false guard. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T02_E257_actor_1_1

### M63_T03_E480_actor_2_2

Source row M63-T03; event E480; actor Board outcome observer. Full guard: G63-4, G63-5, G63-9; receipt_class = new_delivered. Effects: Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T03_E480_actor_2_2

### M63_T04_E480_actor_2_3

Source row M63-T04; event E480; actor Board outcome observer. Full guard: G63-4, G63-5, G63-9; receipt_class = new_delivered. Effects: Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T04_E480_actor_2_3

### M63_T05_E258_actor_2_4

Source row M63-T05; event E258; actor Board outcome observer. Full guard: G63-4, G63-6, G63-7. Effects: Store actual outcomes; mark the forecast ready for scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T05_E258_actor_2_4

### M63_T06_E258_actor_2_5

Source row M63-T06; event E258; actor Board outcome observer. Full guard: G63-4, G63-6, G63-7. Effects: Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T06_E258_actor_2_5

### M63_T07_E259_actor_1_6

Source row M63-T07; event E259; actor Board forecast controller. Full guard: G63-8. Effects: Store the voiding evidence; exclude the forecast from scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T07_E259_actor_1_6

### M63_T08_E259_actor_1_7

Source row M63-T08; event E259; actor Board forecast controller. Full guard: G63-8. Effects: Same; the items that already ended keep their recorded actuals; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T08_E259_actor_1_7

### M63_T09_E480_actor_2_8

Source row M63-T09; event E480; actor Board outcome observer. Full guard: G63-4 false (item not in the population). Effects: Refuse; record a conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T09_E480_actor_2_8

### M63_T09_E480_actor_2_9

Source row M63-T09; event E480; actor Board outcome observer. Full guard: G63-4 false (item not in the population). Effects: Refuse; record a conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T09_E480_actor_2_9

### M63_T09_E258_actor_2_10

Source row M63-T09; event E258; actor Board outcome observer. Full guard: G63-4 false (item not in the population). Effects: Refuse; record a conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T09_E258_actor_2_10

### M63_T09_E258_actor_2_11

Source row M63-T09; event E258; actor Board outcome observer. Full guard: G63-4 false (item not in the population). Effects: Refuse; record a conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T09_E258_actor_2_11

### M63_T10_E480_actor_2_12

Source row M63-T10; event E480; actor Board outcome observer. Full guard: G63-5 or G63-7 unknown (final state not verified, journal gap). Effects: No move; record the missing fact and its owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T10_E480_actor_2_12

### M63_T10_E480_actor_2_13

Source row M63-T10; event E480; actor Board outcome observer. Full guard: G63-5 or G63-7 unknown (final state not verified, journal gap). Effects: No move; record the missing fact and its owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T10_E480_actor_2_13

### M63_T10_E258_actor_2_14

Source row M63-T10; event E258; actor Board outcome observer. Full guard: G63-5 or G63-7 unknown (final state not verified, journal gap). Effects: No move; record the missing fact and its owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T10_E258_actor_2_14

### M63_T10_E258_actor_2_15

Source row M63-T10; event E258; actor Board outcome observer. Full guard: G63-5 or G63-7 unknown (final state not verified, journal gap). Effects: No move; record the missing fact and its owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T10_E258_actor_2_15

### M63_T11_E259_actor_1_16

Source row M63-T11; event E259; actor Board forecast controller. Full guard: G63-8 false or unknown. Effects: Refuse; record why. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T11_E259_actor_1_16

### M63_T11_E259_actor_1_17

Source row M63-T11; event E259; actor Board forecast controller. Full guard: G63-8 false or unknown. Effects: Refuse; record why. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T11_E259_actor_1_17

### M63_T12_E481_actor_3_18

Source row M63-T12; event E481; actor Board forecast clock. Full guard: none. Effects: No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T12_E481_actor_3_18

### M63_T12_E481_actor_3_19

Source row M63-T12; event E481; actor Board forecast clock. Full guard: none. Effects: No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T12_E481_actor_3_19

### M63_T13_E257_actor_1_20

Source row M63-T13; event E257; actor Board forecast controller. Full guard: none. Effects: Refuse. An issued forecast is never changed; a re-plan issues a new forecast. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T13_E257_actor_1_20

### M63_T13_E257_actor_1_21

Source row M63-T13; event E257; actor Board forecast controller. Full guard: none. Effects: Refuse. An issued forecast is never changed; a re-plan issues a new forecast. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T13_E257_actor_1_21

### M63_T14_M63_internal_actor_4_22

Source row M63-T14; event M63-internal; actor Authenticated original event producer. Full guard: duplicate `event_id`. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T14_M63_internal_actor_4_22

### M63_T14_M63_internal_actor_4_23

Source row M63-T14; event M63-internal; actor Authenticated original event producer. Full guard: duplicate `event_id`. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T14_M63_internal_actor_4_23

### M63_T14_M63_internal_actor_4_24

Source row M63-T14; event M63-internal; actor Authenticated original event producer. Full guard: duplicate `event_id`. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T14_M63_internal_actor_4_24

### M63_T14_M63_internal_actor_4_25

Source row M63-T14; event M63-internal; actor Authenticated original event producer. Full guard: duplicate `event_id`. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T14_M63_internal_actor_4_25

### M63_T15_E480_actor_4_26

Source row M63-T15; event E480; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E480_actor_4_26

### M63_T15_E480_actor_4_27

Source row M63-T15; event E480; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E480_actor_4_27

### M63_T15_E258_actor_4_28

Source row M63-T15; event E258; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E258_actor_4_28

### M63_T15_E258_actor_4_29

Source row M63-T15; event E258; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E258_actor_4_29

### M63_T15_E259_actor_4_30

Source row M63-T15; event E259; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E259_actor_4_30

### M63_T15_E259_actor_4_31

Source row M63-T15; event E259; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E259_actor_4_31

### M63_T15_E481_actor_4_32

Source row M63-T15; event E481; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E481_actor_4_32

### M63_T15_E481_actor_4_33

Source row M63-T15; event E481; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep the event as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T15_E481_actor_4_33

### M63_T16_E241_actor_5_34

Source row M63-T16; event E241; actor Board factory journal. Full guard: replayed state equals stored state. Effects: None. If it differs, open a divergence (M32) and keep the stored state until reconciled. Emission: E211 on difference. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T16_E241_actor_5_34

### M63_T16_E241_actor_5_35

Source row M63-T16; event E241; actor Board factory journal. Full guard: replayed state equals stored state. Effects: None. If it differs, open a divergence (M32) and keep the stored state until reconciled. Emission: E211 on difference. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T16_E241_actor_5_35

### M63_T16_E241_actor_5_36

Source row M63-T16; event E241; actor Board factory journal. Full guard: replayed state equals stored state. Effects: None. If it differs, open a divergence (M32) and keep the stored state until reconciled. Emission: E211 on difference. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T16_E241_actor_5_36

### M63_T16_E241_actor_5_37

Source row M63-T16; event E241; actor Board factory journal. Full guard: replayed state equals stored state. Effects: None. If it differs, open a divergence (M32) and keep the stored state until reconciled. Emission: E211 on difference. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T16_E241_actor_5_37

### M63_T17_E480_actor_2_38

Source row M63-T17; event E480; actor Board outcome observer. Full guard: G63-4, G63-5, G63-9; receipt_class = new_cancelled. Effects: Insert cancelled outcome under the same per-item key; derive ended count from set; exclude cancelled item from scoring; no duplicate increment; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T17_E480_actor_2_38

### M63_T17_E480_actor_2_39

Source row M63-T17; event E480; actor Board outcome observer. Full guard: G63-4, G63-5, G63-9; receipt_class = new_cancelled. Effects: Insert cancelled outcome under the same per-item key; derive ended count from set; exclude cancelled item from scoring; no duplicate increment; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T17_E480_actor_2_39

### M63_T18_E228_actor_6_40

Source row M63-T18; event E228; actor Forecast recovery. Full guard: observer run ended. Effects: Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T18_E228_actor_6_40

### M63_T18_E228_actor_6_41

Source row M63-T18; event E228; actor Forecast recovery. Full guard: observer run ended. Effects: Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T18_E228_actor_6_41

### M63_T19_E480_actor_2_42

Source row M63-T19; event E480; actor Board outcome observer. Full guard: receipt_class = exact_repeat; same issuer-qualified item, terminal receipt and outcome already in outcome_set. Effects: Inert receipt; do not increment count, replace actuals or trigger maturity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T19_E480_actor_2_42

### M63_T19_E480_actor_2_43

Source row M63-T19; event E480; actor Board outcome observer. Full guard: receipt_class = exact_repeat; same issuer-qualified item, terminal receipt and outcome already in outcome_set. Effects: Inert receipt; do not increment count, replace actuals or trigger maturity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T19_E480_actor_2_43

### M63_T20_E480_actor_2_44

Source row M63-T20; event E480; actor Board outcome observer. Full guard: receipt_class = conflict; item key occupied by a different terminal receipt or outcome. Effects: Preserve first receipt, block maturity and open M32 conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T20_E480_actor_2_44

### M63_T20_E480_actor_2_45

Source row M63-T20; event E480; actor Board outcome observer. Full guard: receipt_class = conflict; item key occupied by a different terminal receipt or outcome. Effects: Preserve first receipt, block maturity and open M32 conflict. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M63_T20_E480_actor_2_45

## States

| State | Description |
|---|---|
| Issued | Initial. Meaning and obligations defined by Transition decisions. |
| PartlyMatured | Meaning and obligations defined by Transition decisions. |
| Matured | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Voided | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Issued | Issued | M63_T01_E257_actor_1_0 | Qualified_M63_T01_E257_actor_1_0 | |
| Issued | Issued | M63_T02_E257_actor_1_1 | Qualified_M63_T02_E257_actor_1_1 | |
| Issued | PartlyMatured | M63_T03_E480_actor_2_2 | Qualified_M63_T03_E480_actor_2_2 | |
| PartlyMatured | PartlyMatured | M63_T04_E480_actor_2_3 | Qualified_M63_T04_E480_actor_2_3 | |
| Issued | Matured | M63_T05_E258_actor_2_4 | Qualified_M63_T05_E258_actor_2_4 | |
| PartlyMatured | Matured | M63_T06_E258_actor_2_5 | Qualified_M63_T06_E258_actor_2_5 | |
| Issued | Voided | M63_T07_E259_actor_1_6 | Qualified_M63_T07_E259_actor_1_6 | |
| PartlyMatured | Voided | M63_T08_E259_actor_1_7 | Qualified_M63_T08_E259_actor_1_7 | |
| Issued | Issued | M63_T09_E480_actor_2_8 | Qualified_M63_T09_E480_actor_2_8 | |
| PartlyMatured | PartlyMatured | M63_T09_E480_actor_2_9 | Qualified_M63_T09_E480_actor_2_9 | |
| Issued | Issued | M63_T09_E258_actor_2_10 | Qualified_M63_T09_E258_actor_2_10 | |
| PartlyMatured | PartlyMatured | M63_T09_E258_actor_2_11 | Qualified_M63_T09_E258_actor_2_11 | |
| Issued | Issued | M63_T10_E480_actor_2_12 | Qualified_M63_T10_E480_actor_2_12 | |
| PartlyMatured | PartlyMatured | M63_T10_E480_actor_2_13 | Qualified_M63_T10_E480_actor_2_13 | |
| Issued | Issued | M63_T10_E258_actor_2_14 | Qualified_M63_T10_E258_actor_2_14 | |
| PartlyMatured | PartlyMatured | M63_T10_E258_actor_2_15 | Qualified_M63_T10_E258_actor_2_15 | |
| Issued | Issued | M63_T11_E259_actor_1_16 | Qualified_M63_T11_E259_actor_1_16 | |
| PartlyMatured | PartlyMatured | M63_T11_E259_actor_1_17 | Qualified_M63_T11_E259_actor_1_17 | |
| Issued | Issued | M63_T12_E481_actor_3_18 | Qualified_M63_T12_E481_actor_3_18 | |
| PartlyMatured | PartlyMatured | M63_T12_E481_actor_3_19 | Qualified_M63_T12_E481_actor_3_19 | |
| Issued | Issued | M63_T13_E257_actor_1_20 | Qualified_M63_T13_E257_actor_1_20 | |
| PartlyMatured | PartlyMatured | M63_T13_E257_actor_1_21 | Qualified_M63_T13_E257_actor_1_21 | |
| Issued | Issued | M63_T14_M63_internal_actor_4_22 | Qualified_M63_T14_M63_internal_actor_4_22 | |
| PartlyMatured | PartlyMatured | M63_T14_M63_internal_actor_4_23 | Qualified_M63_T14_M63_internal_actor_4_23 | |
| Matured | Matured | M63_T14_M63_internal_actor_4_24 | Qualified_M63_T14_M63_internal_actor_4_24 | |
| Voided | Voided | M63_T14_M63_internal_actor_4_25 | Qualified_M63_T14_M63_internal_actor_4_25 | |
| Matured | Matured | M63_T15_E480_actor_4_26 | Qualified_M63_T15_E480_actor_4_26 | |
| Voided | Voided | M63_T15_E480_actor_4_27 | Qualified_M63_T15_E480_actor_4_27 | |
| Matured | Matured | M63_T15_E258_actor_4_28 | Qualified_M63_T15_E258_actor_4_28 | |
| Voided | Voided | M63_T15_E258_actor_4_29 | Qualified_M63_T15_E258_actor_4_29 | |
| Matured | Matured | M63_T15_E259_actor_4_30 | Qualified_M63_T15_E259_actor_4_30 | |
| Voided | Voided | M63_T15_E259_actor_4_31 | Qualified_M63_T15_E259_actor_4_31 | |
| Matured | Matured | M63_T15_E481_actor_4_32 | Qualified_M63_T15_E481_actor_4_32 | |
| Voided | Voided | M63_T15_E481_actor_4_33 | Qualified_M63_T15_E481_actor_4_33 | |
| Issued | Issued | M63_T16_E241_actor_5_34 | Qualified_M63_T16_E241_actor_5_34 | |
| PartlyMatured | PartlyMatured | M63_T16_E241_actor_5_35 | Qualified_M63_T16_E241_actor_5_35 | |
| Matured | Matured | M63_T16_E241_actor_5_36 | Qualified_M63_T16_E241_actor_5_36 | |
| Voided | Voided | M63_T16_E241_actor_5_37 | Qualified_M63_T16_E241_actor_5_37 | |
| Issued | PartlyMatured | M63_T17_E480_actor_2_38 | Qualified_M63_T17_E480_actor_2_38 | |
| PartlyMatured | PartlyMatured | M63_T17_E480_actor_2_39 | Qualified_M63_T17_E480_actor_2_39 | |
| Issued | Issued | M63_T18_E228_actor_6_40 | Qualified_M63_T18_E228_actor_6_40 | |
| PartlyMatured | PartlyMatured | M63_T18_E228_actor_6_41 | Qualified_M63_T18_E228_actor_6_41 | |
| Issued | Issued | M63_T19_E480_actor_2_42 | Qualified_M63_T19_E480_actor_2_42 | |
| PartlyMatured | PartlyMatured | M63_T19_E480_actor_2_43 | Qualified_M63_T19_E480_actor_2_43 | |
| Issued | Issued | M63_T20_E480_actor_2_44 | Qualified_M63_T20_E480_actor_2_44 | |
| PartlyMatured | PartlyMatured | M63_T20_E480_actor_2_45 | Qualified_M63_T20_E480_actor_2_45 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082/D083/D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 20 source decision rows, 4 states and 46 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Per-item outcome identity

outcome_set is keyed by (forecast_id, issuer-qualified population item). Value includes terminal process-move receipt, outcome, actual finish when evidenced, and original observation cut. Re-reporting the same terminal receipt under a different event_id is inert. A different terminal receipt for an occupied item key opens E003/M32 and cannot replace, add to counts or mature the forecast. E480 records the last item in PartlyMatured too; E258 is accepted only after the stored set covers every population item. Cancellation uses this exact key/rule. A single-item forecast may pass Issued → PartlyMatured → Matured; scoring requires complete delivery receipt/finish evidence and excludes cancelled entries.

## Item receipt refusal rows

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M63-T19 | Issued, PartlyMatured | E480 repeated terminal outcome under a new event ID | Board outcome observer | receipt_class = exact_repeat; same issuer-qualified item, terminal receipt and outcome already in outcome_set | same | Inert receipt; do not increment count, replace actuals or trigger maturity | none |
| M63-T20 | Issued, PartlyMatured | E480 conflicting item outcome | Board outcome observer | receipt_class = conflict; item key occupied by a different terminal receipt or outcome | same | Preserve first receipt, block maturity and open M32 conflict | E003 |

## Journal receipt ownership

E240 is consumed by the exact pending append continuation (not recursively appended or independently replayed as a new process move); it confirms the original fact/sequence and original proposed row before its expected-revision commit.

Rows request append as a local effect using the original domain fact identity. The subject stays at its prior committed revision while append outcome is unresolved; exact M55 receipt permits an idempotent expected-revision commit. Only M55 stage A issues E240, binding original fact and sequence. This machine neither raises E240 nor recursively appends it. Unknown/conflicting receipt requires reconciliation, never a completed transition.

## Actor names and authority resolution

- actor_1: slot profile Board forecast controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Board outcome observer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Board forecast clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Authenticated original event producer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Board factory journal; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Forecast recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Receipt classification before eligibility

receipt_class has exactly new_delivered, new_cancelled, exact_repeat, conflict, unknown or not_applicable; the last is used for non-item inputs and preclassification refusal/late/duplicate paths, never insertion. At one immutable forecast/evidence cut, first verify exact event identity, population key and terminal receipt authority. A previously processed event is exclusive to T14; terminal forecast late evidence is exclusive to T15. Neither reaches the active-item classification below. An out-of-population item reaches only T09; unknown receipt/outcome evidence has receipt_class unknown and selects no move (T10 records the missing evidence without an insertion).

For a new event concerning an active forecast and verified population item, classify the immutable item slot before deriving any eligible_M63_Tnn fact:

| Slot and receipt evidence | receipt_class | Only eligible item row |
|---|---|---|
| Slot absent, verified delivered terminal outcome | new_delivered | T03 from Issued; T04 from PartlyMatured |
| Slot absent, verified cancelled terminal outcome | new_cancelled | T17 |
| Slot occupied, same issuer-qualified terminal receipt AND exact same outcome/finish evidence | exact_repeat | T19 |
| Slot occupied, different terminal receipt OR changed outcome/finish evidence | conflict | T20 |
| Required identity, comparison or terminal authority unknown | unknown | none; retain missing evidence |

Cancelled and delivered are disjoint committed terminal outcomes. A slot cannot be both absent and occupied at the captured revision; CAS loss reloads and reclassifies, never retries insertion with old eligibility. An occupied slot is compared before asking whether an outcome would otherwise be admissible. The same-target rows T04/T17/T19 therefore have pairwise false guard conjunctions even when resolved_target is PartlyMatured; target equality is no tie-break. No row priority or caller-supplied receipt_class is permitted. The observer derives this class from the authoritative immutable outcome_set and original terminal process-move receipt, preserving exact issuer, item, outcome and evidenced finish.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.

## Plan-backed forecast issue

M63-T01 and T02 qualify the exact FR-098 evaluation at the E257 baseline. For a plan-backed item, the forecast binds the same delivery, dependency, batch, milestone and target records used by the Gantt and assignment. A target is only a comparison date. An open producer with a placed prediction may order its dependent; a missing or unplaceable release leaves the item with a typed no-estimate answer. An unreadable governing baseline or unresolved source population refuses issuance for the forecast scope. On a verified baseline, an unreadable item edge (including its reason-kind revision) yields a typed no-estimate for that item while the other items remain eligible for predictions. The saved forecast is immutable. A later plan or evidence cut may issue a new forecast through the existing route. Maturity continues reading original issuance and actual outcomes.

## Declared forecast population

population_binding is an immutable owner-issued population/profile reference. Each item resolves the actual declared source/task-kind definition and revision, exact owning case/revision, eligibility, source authority and compatible forecast lifecycle/evidence rules. Assigned items resolve their real M12 AssignmentCaseBinding rather than a ticket-required shared alias. The owner-defined profile maps actual terminal state IDs and original move receipts to delivered/cancelled outcomes and defines coverage, time and invalidation/supersession semantics; a title or arbitrary object cannot supply that mapping. M06 Change/M43 Batch and M04 plan populations remain initial profiles. A new declared compatible kind, including a non-ticket case, uses the same issue/receipt-set/maturity rows without an event or machine change. Its actual owner proof remains mandatory. No terminal evidence mapping means only that item/profile is unqualified, never a guessed completion or synthetic ticket. Canonical ForecastItemRef/ScopeRef codecs retain their owners; this local projection defines no substitute wire encoding.

population_binding_current is derived from those exact pins and independent owner/issuer evidence on the operation's phase basis: current for a new action, original immutable population and receipts for recorded-fact handling. Positive population-changing/maturity clauses compare it explicitly. Existing item dedup/conflict partitions, sample/evidence cuts, immutable issue and cancellation scoring rules remain unchanged.
