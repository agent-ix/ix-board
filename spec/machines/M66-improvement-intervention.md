---
id: M66
title: "Improvement intervention"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E240
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E267
  - type: consumes
    target: ix://agent-ix/ix-board/E268
  - type: consumes
    target: ix://agent-ix/ix-board/E269
  - type: consumes
    target: ix://agent-ix/ix-board/E270
  - type: consumes
    target: ix://agent-ix/ix-board/E488
  - type: consumes
    target: ix://agent-ix/ix-board/M66-internal
  - type: raises
    target: ix://agent-ix/dev-team/E003
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M66-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Proposed",
  "terminal_states": [
    "Helped",
    "DidNotHelp",
    "Inconclusive",
    "Withdrawn"
  ],
  "actors": [
    {
      "id": "actor_1",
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
      "id": "judgement_request_controller",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M66_T01_E267_actor_1_0",
      "operation": "M66_T01_E267_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E267",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T01_E267_actor_5_1",
      "operation": "M66_T01_E267_actor_5_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E267",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T02_E267_actor_1_2",
      "operation": "M66_T02_E267_actor_1_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E267",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T02_E267_actor_5_3",
      "operation": "M66_T02_E267_actor_5_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E267",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T03_E268_actor_3_4",
      "operation": "M66_T03_E268_actor_3_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T04_E268_actor_3_6",
      "operation": "M66_T04_E268_actor_3_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T05_E268_actor_3_8",
      "operation": "M66_T05_E268_actor_3_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T06_E270_actor_5_10",
      "operation": "M66_T06_E270_actor_5_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T07_E269_actor_6_11",
      "operation": "M66_T07_E269_actor_6_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T08_E269_actor_6_12",
      "operation": "M66_T08_E269_actor_6_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T09_E269_actor_6_13",
      "operation": "M66_T09_E269_actor_6_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M66_T09_E269_actor_6_14",
      "operation": "M66_T09_E269_actor_6_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M66_T10_E270_actor_5_15",
      "operation": "M66_T10_E270_actor_5_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T11_E270_actor_5_16",
      "operation": "M66_T11_E270_actor_5_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T12_E270_actor_5_17",
      "operation": "M66_T12_E270_actor_5_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T13_E270_actor_5_18",
      "operation": "M66_T13_E270_actor_5_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T14_E270_actor_5_19",
      "operation": "M66_T14_E270_actor_5_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T15_E270_actor_5_20",
      "operation": "M66_T15_E270_actor_5_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T15_E270_actor_5_21",
      "operation": "M66_T15_E270_actor_5_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T16_E270_actor_5_22",
      "operation": "M66_T16_E270_actor_5_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T16_E270_actor_5_23",
      "operation": "M66_T16_E270_actor_5_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T17_E488_actor_7_24",
      "operation": "M66_T17_E488_actor_7_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T17_E488_actor_7_25",
      "operation": "M66_T17_E488_actor_7_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T18_E488_actor_8_26",
      "operation": "M66_T18_E488_actor_8_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T18_E269_actor_8_27",
      "operation": "M66_T18_E269_actor_8_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_28",
      "operation": "M66_T19_M66_internal_actor_8_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_29",
      "operation": "M66_T19_M66_internal_actor_8_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_30",
      "operation": "M66_T19_M66_internal_actor_8_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_31",
      "operation": "M66_T19_M66_internal_actor_8_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_32",
      "operation": "M66_T19_M66_internal_actor_8_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_33",
      "operation": "M66_T19_M66_internal_actor_8_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T19_M66_internal_actor_8_34",
      "operation": "M66_T19_M66_internal_actor_8_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "actor_8",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E268_actor_8_35",
      "operation": "M66_T20_E268_actor_8_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E268_actor_8_36",
      "operation": "M66_T20_E268_actor_8_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E268_actor_8_37",
      "operation": "M66_T20_E268_actor_8_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E268_actor_8_38",
      "operation": "M66_T20_E268_actor_8_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E269_actor_8_39",
      "operation": "M66_T20_E269_actor_8_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E269_actor_8_40",
      "operation": "M66_T20_E269_actor_8_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E269_actor_8_41",
      "operation": "M66_T20_E269_actor_8_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E269_actor_8_42",
      "operation": "M66_T20_E269_actor_8_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E269",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E270_actor_8_43",
      "operation": "M66_T20_E270_actor_8_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E270_actor_8_44",
      "operation": "M66_T20_E270_actor_8_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E270_actor_8_45",
      "operation": "M66_T20_E270_actor_8_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E270_actor_8_46",
      "operation": "M66_T20_E270_actor_8_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E488_actor_8_47",
      "operation": "M66_T20_E488_actor_8_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E488_actor_8_48",
      "operation": "M66_T20_E488_actor_8_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E488_actor_8_49",
      "operation": "M66_T20_E488_actor_8_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T20_E488_actor_8_50",
      "operation": "M66_T20_E488_actor_8_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E488",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T21_E268_actor_9_51",
      "operation": "M66_T21_E268_actor_9_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T21_E268_actor_9_52",
      "operation": "M66_T21_E268_actor_9_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E268",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T22_E270_actor_5_53",
      "operation": "M66_T22_E270_actor_5_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E270",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T23_E228_actor_10_54",
      "operation": "M66_T23_E228_actor_10_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T23_E228_actor_10_55",
      "operation": "M66_T23_E228_actor_10_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T23_E228_actor_10_56",
      "operation": "M66_T23_E228_actor_10_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T17_issue_judgement_applied",
      "operation": "M66_T17_issue_judgement_applied",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "judgement_request_controller",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M66_T17_issue_judgement_measuring",
      "operation": "M66_T17_issue_judgement_measuring",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M66-internal",
      "actor": "judgement_request_controller",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M66-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M66_T01_E267_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T01_E267_actor_5_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T02_E267_actor_1_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T02_E267_actor_5_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T03_E268_actor_3_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T04_E268_actor_3_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T05_E268_actor_3_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T06_E270_actor_5_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T07_E269_actor_6_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T08_E269_actor_6_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T09_E269_actor_6_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T09_E269_actor_6_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T10_E270_actor_5_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T11_E270_actor_5_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T12_E270_actor_5_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T13_E270_actor_5_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T14_E270_actor_5_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T15_E270_actor_5_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T15_E270_actor_5_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T16_E270_actor_5_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T16_E270_actor_5_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T17_E488_actor_7_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T17_E488_actor_7_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T18_E488_actor_8_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T18_E269_actor_8_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T19_M66_internal_actor_8_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E268_actor_8_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E268_actor_8_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E268_actor_8_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E268_actor_8_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E269_actor_8_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E269_actor_8_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E269_actor_8_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E269_actor_8_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E270_actor_8_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E270_actor_8_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E270_actor_8_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E270_actor_8_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E488_actor_8_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E488_actor_8_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E488_actor_8_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T20_E488_actor_8_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T21_E268_actor_9_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T21_E268_actor_9_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T22_E270_actor_5_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T23_E228_actor_10_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T23_E228_actor_10_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T23_E228_actor_10_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T17_issue_judgement_applied",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-judgement-request",
          "authority": "ix://agent-ix/ix-board/M66"
        },
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M66_T17_issue_judgement_measuring",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M66-judgement-request",
          "authority": "ix://agent-ix/ix-board/M66"
        },
        {
          "fact": "ix://agent-ix/ix-board/M66-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "window",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E268",
      "expires_as": "ix://agent-ix/ix-board/E488",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E270"
      ]
    }
  ]
}
---
# M66. Improvement intervention

New SPEC for SWM-1621. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

## Header

- Owner: Board factory analysis. Normative business definition: this repository artifact.
- Subject: one deliberate change to how the factory runs, whose effect is to be measured. Identity: `intervention_id` issued by Board analysis. This is not the operational intervention of M14.
- Spec home: `ix-board/spec/machines/improvement/`.
- Initial state: Proposed.
- Terminal states: Helped, DidNotHelp, Inconclusive, Withdrawn.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Proposed: E267 improvement.proposed
    Proposed --> Applied: E268 improvement.applied
    Proposed --> Withdrawn: E270 withdrawn
    Applied --> Measuring: E269 first measurement
    Measuring --> Measuring: E269
    Measuring --> Helped: E270 helped
    Measuring --> DidNotHelp: E270 did not help
    Measuring --> Inconclusive: E270 inconclusive
    Applied --> Inconclusive: E270 inconclusive, window closed
    Applied --> Withdrawn: E270 withdrawn
    Measuring --> Withdrawn: E270 withdrawn
    Helped --> [*]
    DidNotHelp --> [*]
    Inconclusive --> [*]
    Withdrawn --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M66-T01 | (none) | E267 `improvement.proposed` | Coordinator or assessment owner | G66-1, G66-2 | Proposed | Record hypothesis, measure, scope and expected change; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T02 | (none) | E267 | same | G66-1 or G66-2 false | (none) | Refuse | none |
| M66-T03 | Proposed | E268 `improvement.applied` | Authorized owner of the changed rule or arrangement | G66-3, G66-4, approved D105 policy; sealed baseline ends at/before applied_at | Applied | Capture immutable baseline sample set, exact population/measure, application instant and approved post-application window/minimum policy; do not relabel pre-change data; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T04 | Proposed | E268 | same | G66-3 false (no baseline) | Proposed | Refuse (kb `ApplyNeedsBaseline`) | none |
| M66-T05 | Proposed | E268 | same | G66-4 false or unknown | Proposed | Refuse; name the missing authority | none |
| M66-T06 | Proposed | E270 `improvement.ended`, withdrawn | Assessment owner | G66-8 | Withdrawn | Record the reason; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T07 | Applied | E269 `improvement.measured` | Board analysis | G66-5 qualified temporal/population/unique/gap-safe evidence | Measuring | Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count | none |
| M66-T08 | Measuring | E269 | Board analysis | G66-5 qualified temporal/population/unique/gap-safe evidence | Measuring | Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count | none |
| M66-T09 | Applied, Measuring | E269 | Board analysis | G66-5 false (different population or measure) | same | Refuse the measurement | E003 |
| M66-T10 | Measuring | E270, helped | Assessment owner | G66-9, G66-6, G66-7, and the measure moved as expected | Helped | Record the judgement and its figures; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T11 | Measuring | E270, did not help | Assessment owner | G66-9, G66-6, G66-7 | DidNotHelp | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T12 | Measuring | E270, inconclusive | Assessment owner | G66-9, G66-6, G66-7 false | Inconclusive | Record the coverage that was reached; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T13 | Applied | E270, inconclusive | Assessment owner | G66-9, G66-6 (window closed, no measurement) | Inconclusive | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T14 | Measuring | E270, helped or did not help | Assessment owner | G66-7 false or unknown | Measuring | Refuse: a verdict needs the minimum coverage. Inconclusive is the legal exit | none |
| M66-T15 | Applied, Measuring | E270, any verdict | Assessment owner | G66-6 false (window still open) | same | Refuse, except withdrawn | none |
| M66-T16 | Applied, Measuring | E270, withdrawn | Assessment owner | G66-8 | Withdrawn | Record the reason (change reverted, superseded, baseline invalid); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M66-T17 | Applied, Measuring | E488 `improvement.window_elapsed` | Board analysis clock | exact original application/window/clock cause and current revision | same | Capture one original M66-judgement-request intent through M55 append/checkpoint; no duty or fresh request authority from E488. Explicit qualified issue continuation projects the original M68 request | none |
| M66-T18 | Proposed | E488 or E269 | Authenticated original event producer | none | Proposed | Refuse; nothing is applied | none |
| M66-T19 | any | any event already processed | Authenticated original event producer | duplicate | same | None | none |
| M66-T20 | Helped, DidNotHelp, Inconclusive, Withdrawn | E268, E269, E270, E488 | Authenticated original event producer | none | same | Refuse the move; keep E269 as late evidence | none |
| M66-T21 | Proposed | E268 twice from two actors at once | Authorized owner | record revision does not match | Proposed or Applied | The first commit wins; the second is refused as stale | none |

| M66-T22 | Measuring | E270 helped or did_not_help | Assessment owner | comparison of actual figures with the declared direction and size absent or unknown | Measuring | Refuse verdict; require comparable evidence or choose Inconclusive after window close | none |
| M66-T23 | Proposed, Applied, Measuring | E228 interrupted | Assessment recovery | worker interrupted | same | Recover immutable baseline, policy revision and accepted samples; retain judgement duty | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G66-1 hypothesis recorded | The proposal states the measure, the expected direction and size, and the scope | Proposal payload | Refuse |
| G66-2 proposer authorized | The authenticated proposer has a current intervention-proposal capability for this exact program/scope and declared role/task-kind/case context through EVIDENCE-AUTHORITY; coordinator and M67 assessment owner are initial profiles, not exhaustive role definitions | Program record M03 | Refuse |
| G66-3 baseline recorded | The measure, baseline window and sample count before the change are stored | M64 published periods | Refuse |
| G66-4 applier authorized | The actor owns the rule or arrangement being changed, or holds the owner's decision (M23) | Owner record; decision receipt | Refuse |
| G66-5 comparable population | Exact frozen measure/population match; baseline.end <= applied_at <= after.start <= after.end <= declared window.end; same qualified clock domain; every counted sample unique and complete/gap-free for all required sources | Immutable M64 sealed period/sample IDs, original intervals, coverage and journal gap boundaries at captured cut | Refuse samples and causal verdict |
| G66-6 window closed | The declared measurement window has ended | E488 seen | Refuse |
| G66-7 minimum coverage | Cardinality of unique qualified after-sample keys meets approved minimum; gap-overlapping durations and baseline/pre-change/out-of-window samples count zero | Qualified immutable after-set and exact policy revision, not producer-reported raw count | False; no helped/did-not-help verdict |
| G66-8 withdrawal reason | A reason is given and the authenticated actor holds the current exact intervention-withdrawal capability from its independent owner or original applier authority; an assessment-owner label alone is insufficient | Payload | Refuse |
| G66-9 judgement authority | The actual independent intervention/assessment owner qualifies the actor's exact judgement capability, declaration/task-kind/case/scope and original figures under EVIDENCE-AUTHORITY; Assessment owner is the initial profile. Preserve any independent review/owner-decision requirements; proposal or application permission alone cannot judge | Original owner record and scoped grant/decision at the applicable phase cut | No new verdict; current native handler may retain/refuse/reconcile original facts |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Measurement window | Board analysis | E488. No state change |

## Behavioral invariants

1. Applied implies a recorded baseline.
2. Helped and DidNotHelp require the minimum coverage; too few samples can only end Inconclusive or Withdrawn.
3. After the measurement window closes, retain the exact original local judgement intent and responsible owner. An admitted timed duty requires independently qualified M68 request policy/grants; missing deadline stays named local pending and does not manufacture a duty.
4. A rule changes only on a proposal that carries its figures (kb `Coordinator obligations`); the decision to keep or revert the change is the owner's (M23), not this machine's.

## Existing code

| Existing | Disposition |
|---|---|
| kb `Intervention lifecycle`: Applied, Helped, DidNotHelp; record created at Applied by `flow round --intervene`; `judge_helped`, `judge_did_not_help` | Kept: T03, T10, T11. `flow round --intervene` may issue E267 and E268 in one command |
| `flow round` writing `factory.intervention_outcome` | Kept as the producer of E270; old kind stays in the decoder |
| Audit 01 finding: no withdraw exit, too few samples keeps it Applied forever | Changed: Inconclusive (T12, T13) and Withdrawn (T06, T16) |
| Audit 01 finding: the coordinator skill never passes `--intervene`, so no record is ever produced | Changed: the weekly improvement round (M68 duty) must end with either E267 for each change made or a recorded "no change"; see M68 |
| Board stalls and logjam views (audit 02 row 29) | Kept as inputs to a proposal. Operational pushes are M14, separate (T3 9.3) |

## Checks

- Reachable: Proposed (T01); Applied (T03); Measuring (T07); Helped (T10); DidNotHelp (T11); Inconclusive (T12, T13); Withdrawn (T06, T16).
- Exits: Proposed T03, T06; Applied T07, T13, T16; Measuring T10, T11, T12, T16.
- T3 events E267 to E270 all used.
- Missing from the catalogue: the window clock (E488).

## Changes to T3's register

None.



## Authority dispositions

D105 declares minimum-coverage and measurement-window parameters per exact measure with values unset and no defaults. The owner/measure owner sets them before the code ticket; this is not a SPEC hold. Runtime application/judgement requires the configured policy, baseline and positive bounded window, and actual unique sample coverage must satisfy G66-7. D106 requires an E267 proposal for factory process changes, with reviewer confirmation against the changed M02 revision. A judgement records evidence; authority to keep/revert remains M23.

## Input and output closure

Catalogue events named in rows: E003, E228, E240, E267, E268, E269, E270, E488. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| intervention | String | 0..1 |  |
| hypothesis | String | 0..1 |  |
| measure | String | 0..1 |  |
| scope | String | 0..1 |  |
| baseline_periods | String | 0..1 |  |
| measurement_policy_revision | String | 0..1 |  |
| window_end | Timestamp | 0..1 |  |
| minimum_samples | Integer | 0..1 | min: 0 |
| after_coverage | JsonObject | 0..1 |  |
| judgement_owner | String | 0..1 |  |
| judgement_request_intent | JsonObject | 0..1 | |
| judgement_request_command_class | String | 0..1 | |
| judgement_request_issuance_qualified | Boolean | 0..1 | |
| judgement_authority_current | Boolean | 1..1 | |
| eligible_M66_T01 | Boolean | 1..1 | |
| eligible_M66_T02 | Boolean | 1..1 | |
| eligible_M66_T03 | Boolean | 1..1 | |
| eligible_M66_T04 | Boolean | 1..1 | |
| eligible_M66_T05 | Boolean | 1..1 | |
| eligible_M66_T06 | Boolean | 1..1 | |
| eligible_M66_T07 | Boolean | 1..1 | |
| eligible_M66_T08 | Boolean | 1..1 | |
| eligible_M66_T09 | Boolean | 1..1 | |
| eligible_M66_T10 | Boolean | 1..1 | |
| eligible_M66_T11 | Boolean | 1..1 | |
| eligible_M66_T12 | Boolean | 1..1 | |
| eligible_M66_T13 | Boolean | 1..1 | |
| eligible_M66_T14 | Boolean | 1..1 | |
| eligible_M66_T15 | Boolean | 1..1 | |
| eligible_M66_T16 | Boolean | 1..1 | |
| eligible_M66_T17 | Boolean | 1..1 | |
| eligible_M66_T18 | Boolean | 1..1 | |
| eligible_M66_T19 | Boolean | 1..1 | |
| eligible_M66_T20 | Boolean | 1..1 | |
| eligible_M66_T21 | Boolean | 1..1 | |
| eligible_M66_T22 | Boolean | 1..1 | |
| eligible_M66_T23 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M66_T01_E267_actor_1_0

Binding M66_T01_E267_actor_1_0 additionally requires the exact authenticated actor/event and source row M66_T01. eligible_M66_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T01 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T01_E267_actor_5_1

Binding M66_T01_E267_actor_5_1 additionally requires the exact authenticated actor/event and source row M66_T01. eligible_M66_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T01 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T02_E267_actor_1_2

Binding M66_T02_E267_actor_1_2 additionally requires the exact authenticated actor/event and source row M66_T02. eligible_M66_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T02 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T02_E267_actor_5_3

Binding M66_T02_E267_actor_5_3 additionally requires the exact authenticated actor/event and source row M66_T02. eligible_M66_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T02 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T03_E268_actor_3_4

Binding M66_T03_E268_actor_3_4 additionally requires the exact authenticated actor/event and source row M66_T03. eligible_M66_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T03 = true and self.current_state = "Proposed" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T04_E268_actor_3_6

Binding M66_T04_E268_actor_3_6 additionally requires the exact authenticated actor/event and source row M66_T04. eligible_M66_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T04 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T05_E268_actor_3_8

Binding M66_T05_E268_actor_3_8 additionally requires the exact authenticated actor/event and source row M66_T05. eligible_M66_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T05 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T06_E270_actor_5_10

Binding M66_T06_E270_actor_5_10 additionally requires the exact authenticated actor/event and source row M66_T06. eligible_M66_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T06 = true and self.current_state = "Proposed" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T07_E269_actor_6_11

Binding M66_T07_E269_actor_6_11 additionally requires the exact authenticated actor/event and source row M66_T07. eligible_M66_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T07 = true and self.current_state = "Applied" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T08_E269_actor_6_12

Binding M66_T08_E269_actor_6_12 additionally requires the exact authenticated actor/event and source row M66_T08. eligible_M66_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T08 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T09_E269_actor_6_13

Binding M66_T09_E269_actor_6_13 additionally requires the exact authenticated actor/event and source row M66_T09. eligible_M66_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T09 = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T09_E269_actor_6_14

Binding M66_T09_E269_actor_6_14 additionally requires the exact authenticated actor/event and source row M66_T09. eligible_M66_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T09 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T10_E270_actor_5_15

Binding M66_T10_E270_actor_5_15 additionally requires the exact authenticated actor/event and source row M66_T10. eligible_M66_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.judgement_authority_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T10 = true and self.current_state = "Measuring" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T11_E270_actor_5_16

Binding M66_T11_E270_actor_5_16 additionally requires the exact authenticated actor/event and source row M66_T11. eligible_M66_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.judgement_authority_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T11 = true and self.current_state = "Measuring" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T12_E270_actor_5_17

Binding M66_T12_E270_actor_5_17 additionally requires the exact authenticated actor/event and source row M66_T12. eligible_M66_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.judgement_authority_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T12 = true and self.current_state = "Measuring" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T13_E270_actor_5_18

Binding M66_T13_E270_actor_5_18 additionally requires the exact authenticated actor/event and source row M66_T13. eligible_M66_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.judgement_authority_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T13 = true and self.current_state = "Applied" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T14_E270_actor_5_19

Binding M66_T14_E270_actor_5_19 additionally requires the exact authenticated actor/event and source row M66_T14. eligible_M66_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T14 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T15_E270_actor_5_20

Binding M66_T15_E270_actor_5_20 additionally requires the exact authenticated actor/event and source row M66_T15. eligible_M66_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T15 = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T15_E270_actor_5_21

Binding M66_T15_E270_actor_5_21 additionally requires the exact authenticated actor/event and source row M66_T15. eligible_M66_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T15 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T16_E270_actor_5_22

Binding M66_T16_E270_actor_5_22 additionally requires the exact authenticated actor/event and source row M66_T16. eligible_M66_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T16 = true and self.current_state = "Applied" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T16_E270_actor_5_23

Binding M66_T16_E270_actor_5_23 additionally requires the exact authenticated actor/event and source row M66_T16. eligible_M66_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T16 = true and self.current_state = "Measuring" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T17_E488_actor_7_24

The original E488 must join the immutable application/window/clock and current M66 revision before capturing the once-only local intent in M66-judgement-request. It grants no fresh M68 request authority or E274.

Binding M66_T17_E488_actor_7_24 additionally requires the exact authenticated actor/event and source row M66_T17. eligible_M66_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T17 = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T17_E488_actor_7_25

The same exact original-window local-intent rule applies to this Measuring self-loop; changing samples/wrappers does not change its core key.

Binding M66_T17_E488_actor_7_25 additionally requires the exact authenticated actor/event and source row M66_T17. eligible_M66_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T17 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T18_E488_actor_8_26

Binding M66_T18_E488_actor_8_26 additionally requires the exact authenticated actor/event and source row M66_T18. eligible_M66_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T18 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T18_E269_actor_8_27

Binding M66_T18_E269_actor_8_27 additionally requires the exact authenticated actor/event and source row M66_T18. eligible_M66_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T18 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_28

Binding M66_T19_M66_internal_actor_8_28 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_29

Binding M66_T19_M66_internal_actor_8_29 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_30

Binding M66_T19_M66_internal_actor_8_30 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Withdrawn" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_31

Binding M66_T19_M66_internal_actor_8_31 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_32

Binding M66_T19_M66_internal_actor_8_32 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Helped" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_33

Binding M66_T19_M66_internal_actor_8_33 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "DidNotHelp" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T19_M66_internal_actor_8_34

Binding M66_T19_M66_internal_actor_8_34 additionally requires the exact authenticated actor/event and source row M66_T19. eligible_M66_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T19 = true and self.current_state = "Inconclusive" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E268_actor_8_35

Binding M66_T20_E268_actor_8_35 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Withdrawn" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E268_actor_8_36

Binding M66_T20_E268_actor_8_36 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Helped" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E268_actor_8_37

Binding M66_T20_E268_actor_8_37 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "DidNotHelp" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E268_actor_8_38

Binding M66_T20_E268_actor_8_38 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Inconclusive" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E269_actor_8_39

Binding M66_T20_E269_actor_8_39 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Withdrawn" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E269_actor_8_40

Binding M66_T20_E269_actor_8_40 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Helped" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E269_actor_8_41

Binding M66_T20_E269_actor_8_41 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "DidNotHelp" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E269_actor_8_42

Binding M66_T20_E269_actor_8_42 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Inconclusive" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E270_actor_8_43

Binding M66_T20_E270_actor_8_43 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Withdrawn" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E270_actor_8_44

Binding M66_T20_E270_actor_8_44 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Helped" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E270_actor_8_45

Binding M66_T20_E270_actor_8_45 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "DidNotHelp" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E270_actor_8_46

Binding M66_T20_E270_actor_8_46 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Inconclusive" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E488_actor_8_47

Binding M66_T20_E488_actor_8_47 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Withdrawn" and self.resolved_target = "Withdrawn" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E488_actor_8_48

Binding M66_T20_E488_actor_8_48 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Helped" and self.resolved_target = "Helped" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E488_actor_8_49

Binding M66_T20_E488_actor_8_49 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "DidNotHelp" and self.resolved_target = "DidNotHelp" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T20_E488_actor_8_50

Binding M66_T20_E488_actor_8_50 additionally requires the exact authenticated actor/event and source row M66_T20. eligible_M66_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T20 = true and self.current_state = "Inconclusive" and self.resolved_target = "Inconclusive" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T21_E268_actor_9_51

Binding M66_T21_E268_actor_9_51 additionally requires the exact authenticated actor/event and source row M66_T21. eligible_M66_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T21 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T21_E268_actor_9_52

Binding M66_T21_E268_actor_9_52 additionally requires the exact authenticated actor/event and source row M66_T21. eligible_M66_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T21 = true and self.current_state = "Proposed" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T22_E270_actor_5_53

Binding M66_T22_E270_actor_5_53 additionally requires the exact authenticated actor/event and source row M66_T22. eligible_M66_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T22 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T23_E228_actor_10_54

Binding M66_T23_E228_actor_10_54 additionally requires the exact authenticated actor/event and source row M66_T23. eligible_M66_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T23 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T23_E228_actor_10_55

Binding M66_T23_E228_actor_10_55 additionally requires the exact authenticated actor/event and source row M66_T23. eligible_M66_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T23 = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T23_E228_actor_10_56

Binding M66_T23_E228_actor_10_56 additionally requires the exact authenticated actor/event and source row M66_T23. eligible_M66_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M66_T23 = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```


### Qualified_M66_T17_issue_judgement_applied

M66-internal completion_row is M66-T17-issue-judgement-request. Independently qualify the exact existing unissued intent, immutable core key, complete M68 terms/current scoped request grant and M55 journal acknowledgement under M66-judgement-request. This is a new current controller action, never T19 duplicate authority. Unknown deadline/policy/source keeps the local intent unissued.

```filament
self.selected_authority_slot = "judgement_request_controller" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.judgement_request_command_class = "issue_unissued" and self.judgement_request_issuance_qualified = true and self.current_state = "Applied" and self.resolved_target = "Applied" and self.expected_revision = self.subject_revision
```

### Qualified_M66_T17_issue_judgement_measuring

The same complete original-intent/immutable-request qualification applies in Measuring; issued or possibly issued intents cannot select this class.

```filament
self.selected_authority_slot = "judgement_request_controller" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.judgement_request_command_class = "issue_unissued" and self.judgement_request_issuance_qualified = true and self.current_state = "Measuring" and self.resolved_target = "Measuring" and self.expected_revision = self.subject_revision
```

## Operations

### M66_T01_E267_actor_1_0

Source row M66-T01; event E267; actor Coordinator. Full guard: G66-1, G66-2. Effects: Record hypothesis, measure, scope and expected change; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T01_E267_actor_1_0

### M66_T01_E267_actor_5_1

Source row M66-T01; event E267; actor Assessment owner. Full guard: G66-1, G66-2. Effects: Record hypothesis, measure, scope and expected change; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T01_E267_actor_5_1

### M66_T02_E267_actor_1_2

Source row M66-T02; event E267; actor Coordinator. Full guard: G66-1 or G66-2 false. Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T02_E267_actor_1_2

### M66_T02_E267_actor_5_3

Source row M66-T02; event E267; actor Assessment owner. Full guard: G66-1 or G66-2 false. Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T02_E267_actor_5_3

### M66_T03_E268_actor_3_4

Source row M66-T03; event E268; actor Authorized owner of the changed rule or arrangement. Full guard: G66-3, G66-4, approved D105 policy; sealed baseline ends at/before applied_at. Effects: Capture immutable baseline sample set, exact population/measure, application instant and approved post-application window/minimum policy; do not relabel pre-change data; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T03_E268_actor_3_4

### M66_T04_E268_actor_3_6

Source row M66-T04; event E268; actor Authorized owner of the changed rule or arrangement. Full guard: G66-3 false (no baseline). Effects: Refuse (kb `ApplyNeedsBaseline`). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T04_E268_actor_3_6

### M66_T05_E268_actor_3_8

Source row M66-T05; event E268; actor Authorized owner of the changed rule or arrangement. Full guard: G66-4 false or unknown. Effects: Refuse; name the missing authority. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T05_E268_actor_3_8

### M66_T06_E270_actor_5_10

Source row M66-T06; event E270; actor Assessment owner. Full guard: G66-8. Effects: Record the reason; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T06_E270_actor_5_10

### M66_T07_E269_actor_6_11

Source row M66-T07; event E269; actor Board analysis. Full guard: G66-5 qualified temporal/population/unique/gap-safe evidence. Effects: Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T07_E269_actor_6_11

### M66_T08_E269_actor_6_12

Source row M66-T08; event E269; actor Board analysis. Full guard: G66-5 qualified temporal/population/unique/gap-safe evidence. Effects: Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T08_E269_actor_6_12

### M66_T09_E269_actor_6_13

Source row M66-T09; event E269; actor Board analysis. Full guard: G66-5 false (different population or measure). Effects: Refuse the measurement. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T09_E269_actor_6_13

### M66_T09_E269_actor_6_14

Source row M66-T09; event E269; actor Board analysis. Full guard: G66-5 false (different population or measure). Effects: Refuse the measurement. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T09_E269_actor_6_14

### M66_T10_E270_actor_5_15

Source row M66-T10; event E270; actor Assessment owner. Full guard: G66-9, G66-6, G66-7, and the measure moved as expected. Effects: Record the judgement and its figures; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T10_E270_actor_5_15

### M66_T11_E270_actor_5_16

Source row M66-T11; event E270; actor Assessment owner. Full guard: G66-9, G66-6, G66-7. Effects: Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T11_E270_actor_5_16

### M66_T12_E270_actor_5_17

Source row M66-T12; event E270; actor Assessment owner. Full guard: G66-9, G66-6, G66-7 false. Effects: Record the coverage that was reached; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T12_E270_actor_5_17

### M66_T13_E270_actor_5_18

Source row M66-T13; event E270; actor Assessment owner. Full guard: G66-9, G66-6 (window closed, no measurement). Effects: Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T13_E270_actor_5_18

### M66_T14_E270_actor_5_19

Source row M66-T14; event E270; actor Assessment owner. Full guard: G66-7 false or unknown. Effects: Refuse: a verdict needs the minimum coverage. Inconclusive is the legal exit. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T14_E270_actor_5_19

### M66_T15_E270_actor_5_20

Source row M66-T15; event E270; actor Assessment owner. Full guard: G66-6 false (window still open). Effects: Refuse, except withdrawn. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T15_E270_actor_5_20

### M66_T15_E270_actor_5_21

Source row M66-T15; event E270; actor Assessment owner. Full guard: G66-6 false (window still open). Effects: Refuse, except withdrawn. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T15_E270_actor_5_21

### M66_T16_E270_actor_5_22

Source row M66-T16; event E270; actor Assessment owner. Full guard: G66-8. Effects: Record the reason (change reverted, superseded, baseline invalid); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T16_E270_actor_5_22

### M66_T16_E270_actor_5_23

Source row M66-T16; event E270; actor Assessment owner. Full guard: G66-8. Effects: Record the reason (change reverted, superseded, baseline invalid); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T16_E270_actor_5_23

### M66_T17_E488_actor_7_24

Source row M66-T17; event E488; actor Board analysis clock. Full guard: exact original intervention/application/window/clock and current expected revision. Effects: capture one original judgement-request intent through M55 append/checkpoint, with no M68 admission or E274 from this clock fact. See M66-judgement-request and the explicit guarded issue/read continuations. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T17_E488_actor_7_24

### M66_T17_E488_actor_7_25

Source row M66-T17; event E488; actor Board analysis clock. Full guard: exact original intervention/application/window/clock and current expected revision. Effects: capture one original judgement-request intent through M55 append/checkpoint, with no M68 admission or E274 from this clock fact. See M66-judgement-request and the explicit guarded issue/read continuations. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T17_E488_actor_7_25

### M66_T18_E488_actor_8_26

Source row M66-T18; event E488; actor Authenticated original event producer. Full guard: none. Effects: Refuse; nothing is applied. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T18_E488_actor_8_26

### M66_T18_E269_actor_8_27

Source row M66-T18; event E269; actor Authenticated original event producer. Full guard: none. Effects: Refuse; nothing is applied. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T18_E269_actor_8_27

### M66_T19_M66_internal_actor_8_28

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_28

### M66_T19_M66_internal_actor_8_29

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_29

### M66_T19_M66_internal_actor_8_30

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_30

### M66_T19_M66_internal_actor_8_31

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_31

### M66_T19_M66_internal_actor_8_32

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_32

### M66_T19_M66_internal_actor_8_33

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_33

### M66_T19_M66_internal_actor_8_34

Source row M66-T19; event M66-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T19_M66_internal_actor_8_34

### M66_T20_E268_actor_8_35

Source row M66-T20; event E268; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E268_actor_8_35

### M66_T20_E268_actor_8_36

Source row M66-T20; event E268; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E268_actor_8_36

### M66_T20_E268_actor_8_37

Source row M66-T20; event E268; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E268_actor_8_37

### M66_T20_E268_actor_8_38

Source row M66-T20; event E268; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E268_actor_8_38

### M66_T20_E269_actor_8_39

Source row M66-T20; event E269; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E269_actor_8_39

### M66_T20_E269_actor_8_40

Source row M66-T20; event E269; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E269_actor_8_40

### M66_T20_E269_actor_8_41

Source row M66-T20; event E269; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E269_actor_8_41

### M66_T20_E269_actor_8_42

Source row M66-T20; event E269; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E269_actor_8_42

### M66_T20_E270_actor_8_43

Source row M66-T20; event E270; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E270_actor_8_43

### M66_T20_E270_actor_8_44

Source row M66-T20; event E270; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E270_actor_8_44

### M66_T20_E270_actor_8_45

Source row M66-T20; event E270; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E270_actor_8_45

### M66_T20_E270_actor_8_46

Source row M66-T20; event E270; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E270_actor_8_46

### M66_T20_E488_actor_8_47

Source row M66-T20; event E488; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E488_actor_8_47

### M66_T20_E488_actor_8_48

Source row M66-T20; event E488; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E488_actor_8_48

### M66_T20_E488_actor_8_49

Source row M66-T20; event E488; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E488_actor_8_49

### M66_T20_E488_actor_8_50

Source row M66-T20; event E488; actor Authenticated original event producer. Full guard: none. Effects: Refuse the move; keep E269 as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T20_E488_actor_8_50

### M66_T21_E268_actor_9_51

Source row M66-T21; event E268; actor Authorized owner. Full guard: record revision does not match. Effects: The first commit wins; the second is refused as stale. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T21_E268_actor_9_51

### M66_T21_E268_actor_9_52

Source row M66-T21; event E268; actor Authorized owner. Full guard: record revision does not match. Effects: The first commit wins; the second is refused as stale. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T21_E268_actor_9_52

### M66_T22_E270_actor_5_53

Source row M66-T22; event E270; actor Assessment owner. Full guard: comparison of actual figures with the declared direction and size absent or unknown. Effects: Refuse verdict; require comparable evidence or choose Inconclusive after window close. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T22_E270_actor_5_53

### M66_T23_E228_actor_10_54

Source row M66-T23; event E228; actor Assessment recovery. Full guard: worker interrupted. Effects: Recover immutable baseline, policy revision and accepted samples; retain judgement duty. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T23_E228_actor_10_54

### M66_T23_E228_actor_10_55

Source row M66-T23; event E228; actor Assessment recovery. Full guard: worker interrupted. Effects: Recover immutable baseline, policy revision and accepted samples; retain judgement duty. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T23_E228_actor_10_55

### M66_T23_E228_actor_10_56

Source row M66-T23; event E228; actor Assessment recovery. Full guard: worker interrupted. Effects: Recover immutable baseline, policy revision and accepted samples; retain judgement duty. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M66_T23_E228_actor_10_56


### M66_T17_issue_judgement_applied

Same-state T17 continuation for exact M66-internal M66-T17-issue-judgement-request. Freeze complete terms and one original request/outbox under permanent core-key uniqueness, current authority/revision and M55 journal compare, then project only that request into M68-one-shot-duty. The measurement clock/owner label is no grant; M68 independently admits/assigns/accepts/settles and alone may issue E274. Original issued/pending requests are recovered by key, never resent.

Pre: Qualified_M66_T17_issue_judgement_applied

### M66_T17_issue_judgement_measuring

Same-state T17 continuation for exact M66-internal M66-T17-issue-judgement-request. Freeze complete terms and one original request/outbox under permanent core-key uniqueness, current authority/revision and M55 journal compare, then project only that request into M68-one-shot-duty. The measurement clock/owner label is no grant; M68 independently admits/assigns/accepts/settles and alone may issue E274. Original issued/pending requests are recovered by key, never resent.

Pre: Qualified_M66_T17_issue_judgement_measuring

## States

| State | Description |
|---|---|
| Proposed | Initial. Meaning and obligations defined by Transition decisions. |
| Applied | Meaning and obligations defined by Transition decisions. |
| Withdrawn | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Measuring | Meaning and obligations defined by Transition decisions. |
| Helped | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| DidNotHelp | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Inconclusive | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Proposed | M66_T01_E267_actor_1_0 | Qualified_M66_T01_E267_actor_1_0 | |
| Proposed | Proposed | M66_T01_E267_actor_5_1 | Qualified_M66_T01_E267_actor_5_1 | |
| Proposed | Proposed | M66_T02_E267_actor_1_2 | Qualified_M66_T02_E267_actor_1_2 | |
| Proposed | Proposed | M66_T02_E267_actor_5_3 | Qualified_M66_T02_E267_actor_5_3 | |
| Proposed | Applied | M66_T03_E268_actor_3_4 | Qualified_M66_T03_E268_actor_3_4 | |
| Proposed | Proposed | M66_T04_E268_actor_3_6 | Qualified_M66_T04_E268_actor_3_6 | |
| Proposed | Proposed | M66_T05_E268_actor_3_8 | Qualified_M66_T05_E268_actor_3_8 | |
| Proposed | Withdrawn | M66_T06_E270_actor_5_10 | Qualified_M66_T06_E270_actor_5_10 | |
| Applied | Measuring | M66_T07_E269_actor_6_11 | Qualified_M66_T07_E269_actor_6_11 | |
| Measuring | Measuring | M66_T08_E269_actor_6_12 | Qualified_M66_T08_E269_actor_6_12 | |
| Applied | Applied | M66_T09_E269_actor_6_13 | Qualified_M66_T09_E269_actor_6_13 | |
| Measuring | Measuring | M66_T09_E269_actor_6_14 | Qualified_M66_T09_E269_actor_6_14 | |
| Measuring | Helped | M66_T10_E270_actor_5_15 | Qualified_M66_T10_E270_actor_5_15 | |
| Measuring | DidNotHelp | M66_T11_E270_actor_5_16 | Qualified_M66_T11_E270_actor_5_16 | |
| Measuring | Inconclusive | M66_T12_E270_actor_5_17 | Qualified_M66_T12_E270_actor_5_17 | |
| Applied | Inconclusive | M66_T13_E270_actor_5_18 | Qualified_M66_T13_E270_actor_5_18 | |
| Measuring | Measuring | M66_T14_E270_actor_5_19 | Qualified_M66_T14_E270_actor_5_19 | |
| Applied | Applied | M66_T15_E270_actor_5_20 | Qualified_M66_T15_E270_actor_5_20 | |
| Measuring | Measuring | M66_T15_E270_actor_5_21 | Qualified_M66_T15_E270_actor_5_21 | |
| Applied | Withdrawn | M66_T16_E270_actor_5_22 | Qualified_M66_T16_E270_actor_5_22 | |
| Measuring | Withdrawn | M66_T16_E270_actor_5_23 | Qualified_M66_T16_E270_actor_5_23 | |
| Applied | Applied | M66_T17_E488_actor_7_24 | Qualified_M66_T17_E488_actor_7_24 | |
| Measuring | Measuring | M66_T17_E488_actor_7_25 | Qualified_M66_T17_E488_actor_7_25 | |
| Applied | Applied | M66_T17_issue_judgement_applied | Qualified_M66_T17_issue_judgement_applied | |
| Measuring | Measuring | M66_T17_issue_judgement_measuring | Qualified_M66_T17_issue_judgement_measuring | |
| Proposed | Proposed | M66_T18_E488_actor_8_26 | Qualified_M66_T18_E488_actor_8_26 | |
| Proposed | Proposed | M66_T18_E269_actor_8_27 | Qualified_M66_T18_E269_actor_8_27 | |
| Proposed | Proposed | M66_T19_M66_internal_actor_8_28 | Qualified_M66_T19_M66_internal_actor_8_28 | |
| Applied | Applied | M66_T19_M66_internal_actor_8_29 | Qualified_M66_T19_M66_internal_actor_8_29 | |
| Withdrawn | Withdrawn | M66_T19_M66_internal_actor_8_30 | Qualified_M66_T19_M66_internal_actor_8_30 | |
| Measuring | Measuring | M66_T19_M66_internal_actor_8_31 | Qualified_M66_T19_M66_internal_actor_8_31 | |
| Helped | Helped | M66_T19_M66_internal_actor_8_32 | Qualified_M66_T19_M66_internal_actor_8_32 | |
| DidNotHelp | DidNotHelp | M66_T19_M66_internal_actor_8_33 | Qualified_M66_T19_M66_internal_actor_8_33 | |
| Inconclusive | Inconclusive | M66_T19_M66_internal_actor_8_34 | Qualified_M66_T19_M66_internal_actor_8_34 | |
| Withdrawn | Withdrawn | M66_T20_E268_actor_8_35 | Qualified_M66_T20_E268_actor_8_35 | |
| Helped | Helped | M66_T20_E268_actor_8_36 | Qualified_M66_T20_E268_actor_8_36 | |
| DidNotHelp | DidNotHelp | M66_T20_E268_actor_8_37 | Qualified_M66_T20_E268_actor_8_37 | |
| Inconclusive | Inconclusive | M66_T20_E268_actor_8_38 | Qualified_M66_T20_E268_actor_8_38 | |
| Withdrawn | Withdrawn | M66_T20_E269_actor_8_39 | Qualified_M66_T20_E269_actor_8_39 | |
| Helped | Helped | M66_T20_E269_actor_8_40 | Qualified_M66_T20_E269_actor_8_40 | |
| DidNotHelp | DidNotHelp | M66_T20_E269_actor_8_41 | Qualified_M66_T20_E269_actor_8_41 | |
| Inconclusive | Inconclusive | M66_T20_E269_actor_8_42 | Qualified_M66_T20_E269_actor_8_42 | |
| Withdrawn | Withdrawn | M66_T20_E270_actor_8_43 | Qualified_M66_T20_E270_actor_8_43 | |
| Helped | Helped | M66_T20_E270_actor_8_44 | Qualified_M66_T20_E270_actor_8_44 | |
| DidNotHelp | DidNotHelp | M66_T20_E270_actor_8_45 | Qualified_M66_T20_E270_actor_8_45 | |
| Inconclusive | Inconclusive | M66_T20_E270_actor_8_46 | Qualified_M66_T20_E270_actor_8_46 | |
| Withdrawn | Withdrawn | M66_T20_E488_actor_8_47 | Qualified_M66_T20_E488_actor_8_47 | |
| Helped | Helped | M66_T20_E488_actor_8_48 | Qualified_M66_T20_E488_actor_8_48 | |
| DidNotHelp | DidNotHelp | M66_T20_E488_actor_8_49 | Qualified_M66_T20_E488_actor_8_49 | |
| Inconclusive | Inconclusive | M66_T20_E488_actor_8_50 | Qualified_M66_T20_E488_actor_8_50 | |
| Proposed | Proposed | M66_T21_E268_actor_9_51 | Qualified_M66_T21_E268_actor_9_51 | |
| Proposed | Applied | M66_T21_E268_actor_9_52 | Qualified_M66_T21_E268_actor_9_52 | |
| Measuring | Measuring | M66_T22_E270_actor_5_53 | Qualified_M66_T22_E270_actor_5_53 | |
| Proposed | Proposed | M66_T23_E228_actor_10_54 | Qualified_M66_T23_E228_actor_10_54 | |
| Applied | Applied | M66_T23_E228_actor_10_55 | Qualified_M66_T23_E228_actor_10_55 | |
| Measuring | Measuring | M66_T23_E228_actor_10_56 | Qualified_M66_T23_E228_actor_10_56 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082/D083/D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 23 source decision rows, 7 states and 57 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Temporal and sample qualification

Baseline is sealed before application, with interval end no later than applied_at. An after sample is keyed by (issuer, series, original period, sealed revision, sample key), independently of re-publication attempt or event ID. Only exact declared population/measure and qualified common-clock intervals inside [applied_at, window_end] enter the after-set. A duration overlapping any required-source gap, incomplete coverage or unknown occurrence is excluded and names the gap. Duplicate publication/measurement events cannot increase sample count. A conflicting revision/key is quarantined until M32; replacement is new evidence and never rewrites the original judgement cut. G66-6 requires the bound E488 clock instance, and G66-7 reads the unique qualified set. These rules choose no D105 numeric default.

## Journal receipt ownership

E240 is consumed by the exact pending append continuation (not recursively appended or independently replayed as a new process move); it confirms the original fact/sequence and original proposed row before its expected-revision commit.

Rows request append as a local effect using the original domain fact identity. The subject stays at its prior committed revision while append outcome is unresolved; exact M55 receipt permits an idempotent expected-revision commit. Only M55 stage A issues E240, binding original fact and sequence. This machine neither raises E240 nor recursively appends it. Unknown/conflicting receipt requires reconciliation, never a completed transition.

## Actor names and authority resolution

- actor_1: slot profile Coordinator; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Authorized owner of the changed rule or arrangement; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Assessment owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Board analysis; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Board analysis clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Authenticated original event producer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Authorized owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Assessment recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.

## Per-measure parameter register

D105 declares minimum_samples/coverage and measurement_window separately for each exact measure reference/policy revision, with values unset and owner/measure-owner authority. [EVIDENCE-PARAMETERS](ix://agent-ix/ix-board/EVIDENCE-PARAMETERS) is the normative keyed declaration. Values must be set before the code ticket, not before SPEC acceptance. Runtime T03/G66-6/G66-7 still require the configured exact policy and qualified evidence; no guessed threshold or clock value is armed.

## Declared judgement authority

judgement_authority_current is a verified projection of G66-9 for the exact intervention and figures, using the actual independent owner record and row-specific judgement grant. A new approved role with this compatible capability may use the existing judgement slot; a title, proposal grant, application grant or self-asserted verdict cannot. New verdicts require current grant/revision/scope; recorded-fact recovery retains its original judgement/authority without renewing a revoked workflow grant and cannot issue a new verdict. Keeping/reverting a rule remains M23; independent review and E240 issuance remain with their original owners.

## Original judgement request continuations

[M66-judgement-request](../contracts/M66-judgement-request.md) defines the stable original intent, separate unissued/issued terms, qualified M68 projection and custody. Only the two explicit issue continuations can upgrade an unissued intent when policy arrives. The exact no-effect recovery command is M66-internal completion_row M66-T19-original-judgement-read, selected through the existing T19 same-state binding for the current phase (including terminal). It must resolve the already processed original E488/intent and current native recorded-fact read authority, and only returns the original M68 owner/key/terms/admission/instance/settlement. T19 remains no-effect: it cannot freeze terms, send, create a duty or acquire new request authority. An unreadable index stays pending; a terminal outcome after possible issuance preserves original custody and uses M68's owning settlement route. No new state or From/To pair is introduced.

The focused [original judgement and cause-class checks](../formal/Evidence-M66-T32-fix-checks.md) exercise both source states, independent M68 assignment/settlement, original recovery and five adverse mutation histories. They are bounded specification evidence, not installed-provider qualification.
