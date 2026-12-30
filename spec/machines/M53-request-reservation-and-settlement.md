---
id: M53
title: "Request reservation and settlement"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E222
  - type: consumes
    target: ix://agent-ix/ix-board/E224
  - type: consumes
    target: ix://agent-ix/ix-board/E225
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E229
  - type: consumes
    target: ix://agent-ix/ix-board/E232
  - type: consumes
    target: ix://agent-ix/ix-board/E233
  - type: consumes
    target: ix://agent-ix/ix-board/E234
  - type: consumes
    target: ix://agent-ix/ix-board/E236
  - type: consumes
    target: ix://agent-ix/ix-board/E442
  - type: consumes
    target: ix://agent-ix/ix-board/M53-internal
  - type: raises
    target: ix://agent-ix/ix-board/E224
  - type: raises
    target: ix://agent-ix/ix-board/E229
  - type: raises
    target: ix://agent-ix/ix-board/E231
  - type: raises
    target: ix://agent-ix/ix-board/E232
  - type: raises
    target: ix://agent-ix/ix-board/E233
  - type: raises
    target: ix://agent-ix/ix-board/E234
  - type: raises
    target: ix://agent-ix/ix-board/E235
  - type: raises
    target: ix://agent-ix/ix-board/E442
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M53-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Proposed",
  "terminal_states": [
    "Settled",
    "Refused",
    "Deferred",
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
    }
  ],
  "transitions": [
    {
      "id": "M53_T01_E222_actor_1_0",
      "operation": "M53_T01_E222_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T02_E232_actor_2_1",
      "operation": "M53_T02_E232_actor_2_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E232"
      ]
    },
    {
      "id": "M53_T03_E233_actor_2_2",
      "operation": "M53_T03_E233_actor_2_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E233",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "M53_T04_E229_actor_3_3",
      "operation": "M53_T04_E229_actor_3_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M53_T05_E229_actor_2_4",
      "operation": "M53_T05_E229_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M53_T06_E224_actor_4_5",
      "operation": "M53_T06_E224_actor_4_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E224"
      ]
    },
    {
      "id": "M53_T07_E442_actor_5_6",
      "operation": "M53_T07_E442_actor_5_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E442",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E442"
      ]
    },
    {
      "id": "M53_T08_E225_actor_7_8",
      "operation": "M53_T08_E225_actor_7_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E231"
      ]
    },
    {
      "id": "M53_T09_E228_actor_7_9",
      "operation": "M53_T09_E228_actor_7_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E231",
        "ix://agent-ix/ix-board/E235"
      ]
    },
    {
      "id": "M53_T10_E228_actor_4_10",
      "operation": "M53_T10_E228_actor_4_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T11_E234_actor_2_11",
      "operation": "M53_T11_E234_actor_2_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E234"
      ]
    },
    {
      "id": "M53_T12_E234_actor_2_12",
      "operation": "M53_T12_E234_actor_2_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E234"
      ]
    },
    {
      "id": "M53_T13_E236_actor_8_13",
      "operation": "M53_T13_E236_actor_8_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E236",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E234"
      ]
    },
    {
      "id": "M53_T14_E224_actor_4_14",
      "operation": "M53_T14_E224_actor_4_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T14_E224_actor_4_15",
      "operation": "M53_T14_E224_actor_4_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T15_M53_internal_actor_9_16",
      "operation": "M53_T15_M53_internal_actor_9_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M53-internal",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E442"
      ]
    },
    {
      "id": "M53_T16_M53_internal_actor_9_17",
      "operation": "M53_T16_M53_internal_actor_9_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M53-internal",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T17_E229_actor_2_18",
      "operation": "M53_T17_E229_actor_2_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M53_T18_E234_actor_2_19",
      "operation": "M53_T18_E234_actor_2_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T18_E234_actor_2_20",
      "operation": "M53_T18_E234_actor_2_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T18_E234_actor_2_21",
      "operation": "M53_T18_E234_actor_2_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M53_T18_E234_actor_2_22",
      "operation": "M53_T18_E234_actor_2_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E234",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M53-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M53_T01_E222_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T02_E232_actor_2_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T03_E233_actor_2_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T04_E229_actor_3_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T05_E229_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T06_E224_actor_4_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T07_E442_actor_5_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T08_E225_actor_7_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T09_E228_actor_7_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T10_E228_actor_4_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T11_E234_actor_2_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T12_E234_actor_2_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T13_E236_actor_8_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T14_E224_actor_4_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T14_E224_actor_4_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T15_M53_internal_actor_9_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T16_M53_internal_actor_9_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T17_E229_actor_2_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T18_E234_actor_2_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T18_E234_actor_2_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T18_E234_actor_2_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M53_T18_E234_actor_2_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M53-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "reservation",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E232",
      "expires_as": "ix://agent-ix/ix-board/E442",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E234",
        "ix://agent-ix/ix-board/E442"
      ]
    }
  ]
}
---
# M53. Request reservation and settlement

New SPEC for SWM-1563. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board source admission. **Subject:** one physical provider request, identified by source run ID, attempt sequence and page. **Spec home:** `ix-board/spec/machines/request-reservation/`. **Initial:** Proposed. **Terminal:** Settled, Refused, Deferred, Expired.

```mermaid
stateDiagram-v2
    [*] --> Proposed
    Proposed --> Reserved: E232
    Proposed --> Refused: E233
    Proposed --> Deferred: E229
    Reserved --> Dispatched: E224
    Reserved --> Expired: E442
    Dispatched --> Answered: E225
    Dispatched --> Answered: E228 with response
    Dispatched --> Uncertain: E228 no response
    Answered --> Settled: E234
    Uncertain --> Settled: E234 conservative
    Settled --> [*]
    Refused --> [*]
    Deferred --> [*]
    Expired --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M53-T01 | (none) | E222 `source.requested` (per request or page) | Source layer | G53.1 | Proposed | Compute cost estimate per dimension | none |
| M53-T02 | Proposed | E232 `quota.reserved` | Quota gate | G53.2, G53.3 for every applicable dimension | Reserved | One SQLite transaction: decrement run budget, insert reservation; for shared-production-credential background work also an atomic Relay Redis reservation keyed by real quota identity, dimension and reset generation (D082/T1 8.5); operator work retains the server-evidence path without a background Redis reservation | E232 |
| M53-T03 | Proposed | E233 `quota.held` | Quota gate | G53.3 false for any dimension | Refused | Record hold reason and retry time; nothing dispatched | E233 |
| M53-T04 | Proposed | E229 `source.deferred` | Budget controller | G53.2 false (command ceiling or run deadline) | Deferred | Record `CommandLimit`; unfinished work retained | E229 |
| M53-T05 | Proposed | E229 | Quota gate | cross-host reservation store unavailable and caller is background | Deferred | Shared-production-credential background work defers while its atomic Relay Redis reservation is unavailable; operator work retains M52 server-evidence admission and no background-store bypass is granted | E229 |
| M53-T06 | Reserved | E224 `source.fetch_started` | Source adapter | G53.4 and exact live owner at atomic before-send fence | Dispatched | Before any provider call, atomically consume reservation and commit Dispatched with immutable invocation fence, owner and original deadline; only that fenced worker may invoke once. Sending follows the committed fence, never precedes it | E224 |
| M53-T07 | Reserved | E442 `quota.reservation_expired` | Reservation clock | Run ended; authoritative reservation store proves no before-send fence ever committed; owner fenced/gone so no later dispatch can occur | Expired | Expire/refund only the verified unconsumed reservation; missing or unreadable evidence does not prove absence | E442 |
| M53-T08 | Dispatched | E225 `source.page_received` | Provider adapter | response received (success or 304) | Answered | Record actual complexity and server evidence | E231 |
| M53-T09 | Dispatched | E228 `source.failed` | Provider adapter | an HTTP or GraphQL error response was received | Answered | A failed attempt still costs its request | E231 where headers exist; E235 on a rate limit |
| M53-T10 | Dispatched | E228 | Source adapter | no response: timeout, connection loss, process crash recovery | Uncertain | Keep the reservation charged | none |
| M53-T11 | Answered | E234 `quota.settled` | Quota gate | none | Settled | Replace estimate with actual cost; release any excess | E234 |
| M53-T12 | Uncertain | E234 | Quota gate | later server evidence (E231) or window change (E236) accounts for the request | Settled | Settle at the full estimated cost; never refund an uncertain request | E234 |
| M53-T13 | Uncertain | E236 `quota.window_changed` | Quota clock | reset generation changed | Settled | Drop the charge with the old window; record as uncertain in `source_attempts` | E234 |
| M53-T14 | Reserved, Dispatched | E224 repeated for the same reservation | Source adapter | duplicate dispatch attempt | unchanged | Refused; a retry needs a new reservation | none |
| M53-T15 | Reserved | process crash between reservation and dispatch, found at next start | Quota gate recovery | Authoritative atomic reservation record proves unconsumed/no before-send fence and original owner cannot invoke late | Expired | As T07 only for proven unconsumed reservation; unknown fence/store remains charged and blocked for reconciliation, never refunded | E442 |
| M53-T16 | Dispatched | process crash after dispatch, found at next start | Quota gate recovery | Committed before-send fence, with or without send acknowledgement; no settled completion | Uncertain | Stay charged at full estimate; M31 reconciles Mutation. Crash before actual call is still uncertain unless final nonexecution is proved | none |

Mutations (purpose Mutation) use the same rows. A lost mutation response is Uncertain here and `CommitUnknown` in M31; this machine never repeats the request.

| M53-T17 | Proposed | E229 policy missing | Quota gate | current provisional D082/D083 policy binding or superseding owner override unresolved, mismatched or unknown | Deferred | No shared-credential spend, including operator bypass; name missing policy | E229 |
| M53-T18 | any terminal | E234 repeated | Quota gate | exact settlement identity and content already recorded | unchanged | Return recorded settlement; no second refund | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G53.1 | The request belongs to a declared operation of the run's command contract | Command contract registry | Refuse |
| G53.2 | The run has a remaining permit for this source and remaining time | `RunBudget`, shared by all workers and client instances of the run | No permit |
| G53.3 | M52 admits the caller class for the dimension | M52 state and stored evidence | Hold with `EvidenceUnavailable` |
| G53.4 | Reservation unconsumed, exact owner current, run live, expected revision matches; the same transaction consumes the only invocation permit | Authoritative reservation/fence record | No invocation or refund; reconcile |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Reservation lifetime (bounded by the run deadline) | M53 | E442 |
| Cross-host background reservation lifetime in Redis | M53 | E442 |

## Behavioral invariants

1. One reservation authorises at most one before-send fence and provider invocation. A committed fence remains charged after crash even if actual sending is unknown.
2. Cache hits consume no reservation; refusals before dispatch are recorded separately from sends.
3. Constructing a second client inside a run cannot reset the run's budget.
4. Settlement is conservative: an uncertain request stays charged.
5. A `source_runs` row exists for every run, including one that sent nothing.

## Existing code

| Code | Disposition |
|---|---|
| Transactional SQLite reservations, response settlement, `linear_request_events` | Kept; extended with run identity, dispatch and completion records |
| Reservation-time-only event write | Changed: dispatch and completion recorded separately |
| Unbounded `.output()` on `gh` and uncounted child-process requests | Removed |
| `request_runs` | Becomes `source_runs`, `source_attempts` |

## Checks

- Reachable: Proposed T01; Reserved T02; Dispatched T06; Answered T08; Uncertain T10; Settled T11; Refused T03; Deferred T04; Expired T07.
- Exits: Proposed (T02 to T05), Reserved (T06, T07), Dispatched (T08 to T10), Answered (T11), Uncertain (T12, T13).
- T3 lists E222, E224 to E230, E231 to E236. Used: E222, E224, E225, E228, E229, E231 to E236. Not used: E226 `source.validated`, E227 `source.published`, E230 `cache.invalidated`; they concern the reading and the cache, not a physical request, and should be dropped from this machine's list.
- New: E442.



## Authority dispositions

D082 provisionally adopts T1 second-level shared-production-credential reservation: background work reserves atomically in existing Relay Redis by actual quota identity/dimension/reset generation in addition to local run accounting. Unavailable shared reservation defers that background work; operator work retains M52 server-evidence admission, including common reserve/backoff, and does not require a background Redis reservation. D083 provisionally supplies250/500 request reserves and60s evidence horizon; an explicit owner override supersedes the captured policy revision. Credentials from unrelated quota pools are never combined. D086 leaves protected mutation success to M31.

## Input and output closure

Catalogue events named in rows: E222, E224, E225, E228, E229, E231, E232, E233, E234, E235, E236, E442. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| attempt_sequence | Integer | 0..1 | min: 0 |
| page | Integer | 0..1 | min: 0 |
| quota_identity | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| reservation | String | 0..1 |  |
| estimated_cost | Integer | 0..1 | min: 0 |
| actual_cost | Integer | 0..1 | min: 0 |
| dispatch_at | Timestamp | 0..1 |  |
| completion_at | Timestamp | 0..1 |  |
| settlement_kind | String | 0..1 |  |
| eligible_M53_T01 | Boolean | 1..1 | |
| eligible_M53_T02 | Boolean | 1..1 | |
| eligible_M53_T03 | Boolean | 1..1 | |
| eligible_M53_T04 | Boolean | 1..1 | |
| eligible_M53_T05 | Boolean | 1..1 | |
| eligible_M53_T06 | Boolean | 1..1 | |
| eligible_M53_T07 | Boolean | 1..1 | |
| eligible_M53_T08 | Boolean | 1..1 | |
| eligible_M53_T09 | Boolean | 1..1 | |
| eligible_M53_T10 | Boolean | 1..1 | |
| eligible_M53_T11 | Boolean | 1..1 | |
| eligible_M53_T12 | Boolean | 1..1 | |
| eligible_M53_T13 | Boolean | 1..1 | |
| eligible_M53_T14 | Boolean | 1..1 | |
| eligible_M53_T15 | Boolean | 1..1 | |
| eligible_M53_T16 | Boolean | 1..1 | |
| eligible_M53_T17 | Boolean | 1..1 | |
| eligible_M53_T18 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M53_T01_E222_actor_1_0

Binding M53_T01_E222_actor_1_0 additionally requires the exact authenticated actor/event and source row M53_T01. eligible_M53_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T01 = true and self.current_state = "Proposed" and self.resolved_target = "Proposed" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T02_E232_actor_2_1

Binding M53_T02_E232_actor_2_1 additionally requires the exact authenticated actor/event and source row M53_T02. eligible_M53_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T02 = true and self.current_state = "Proposed" and self.resolved_target = "Reserved" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T03_E233_actor_2_2

Binding M53_T03_E233_actor_2_2 additionally requires the exact authenticated actor/event and source row M53_T03. eligible_M53_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T03 = true and self.current_state = "Proposed" and self.resolved_target = "Refused" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T04_E229_actor_3_3

Binding M53_T04_E229_actor_3_3 additionally requires the exact authenticated actor/event and source row M53_T04. eligible_M53_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T04 = true and self.current_state = "Proposed" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T05_E229_actor_2_4

Binding M53_T05_E229_actor_2_4 additionally requires the exact authenticated actor/event and source row M53_T05. eligible_M53_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T05 = true and self.current_state = "Proposed" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T06_E224_actor_4_5

Binding M53_T06_E224_actor_4_5 additionally requires the exact authenticated actor/event and source row M53_T06. eligible_M53_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T06 = true and self.current_state = "Reserved" and self.resolved_target = "Dispatched" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T07_E442_actor_5_6

Binding M53_T07_E442_actor_5_6 additionally requires the exact authenticated actor/event and source row M53_T07. eligible_M53_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T07 = true and self.current_state = "Reserved" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T08_E225_actor_7_8

Binding M53_T08_E225_actor_7_8 additionally requires the exact authenticated actor/event and source row M53_T08. eligible_M53_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T08 = true and self.current_state = "Dispatched" and self.resolved_target = "Answered" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T09_E228_actor_7_9

Binding M53_T09_E228_actor_7_9 additionally requires the exact authenticated actor/event and source row M53_T09. eligible_M53_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T09 = true and self.current_state = "Dispatched" and self.resolved_target = "Answered" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T10_E228_actor_4_10

Binding M53_T10_E228_actor_4_10 additionally requires the exact authenticated actor/event and source row M53_T10. eligible_M53_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T10 = true and self.current_state = "Dispatched" and self.resolved_target = "Uncertain" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T11_E234_actor_2_11

Binding M53_T11_E234_actor_2_11 additionally requires the exact authenticated actor/event and source row M53_T11. eligible_M53_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T11 = true and self.current_state = "Answered" and self.resolved_target = "Settled" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T12_E234_actor_2_12

Binding M53_T12_E234_actor_2_12 additionally requires the exact authenticated actor/event and source row M53_T12. eligible_M53_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T12 = true and self.current_state = "Uncertain" and self.resolved_target = "Settled" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T13_E236_actor_8_13

Binding M53_T13_E236_actor_8_13 additionally requires the exact authenticated actor/event and source row M53_T13. eligible_M53_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T13 = true and self.current_state = "Uncertain" and self.resolved_target = "Settled" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T14_E224_actor_4_14

Binding M53_T14_E224_actor_4_14 additionally requires the exact authenticated actor/event and source row M53_T14. eligible_M53_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T14 = true and self.current_state = "Reserved" and self.resolved_target = "Reserved" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T14_E224_actor_4_15

Binding M53_T14_E224_actor_4_15 additionally requires the exact authenticated actor/event and source row M53_T14. eligible_M53_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T14 = true and self.current_state = "Dispatched" and self.resolved_target = "Dispatched" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T15_M53_internal_actor_9_16

Binding M53_T15_M53_internal_actor_9_16 additionally requires the exact authenticated actor/event and source row M53_T15. eligible_M53_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T15 = true and self.current_state = "Reserved" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T16_M53_internal_actor_9_17

Binding M53_T16_M53_internal_actor_9_17 additionally requires the exact authenticated actor/event and source row M53_T16. eligible_M53_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T16 = true and self.current_state = "Dispatched" and self.resolved_target = "Uncertain" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T17_E229_actor_2_18

Binding M53_T17_E229_actor_2_18 additionally requires the exact authenticated actor/event and source row M53_T17. eligible_M53_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T17 = true and self.current_state = "Proposed" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T18_E234_actor_2_19

Binding M53_T18_E234_actor_2_19 additionally requires the exact authenticated actor/event and source row M53_T18. eligible_M53_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T18 = true and self.current_state = "Refused" and self.resolved_target = "Refused" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T18_E234_actor_2_20

Binding M53_T18_E234_actor_2_20 additionally requires the exact authenticated actor/event and source row M53_T18. eligible_M53_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T18 = true and self.current_state = "Deferred" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T18_E234_actor_2_21

Binding M53_T18_E234_actor_2_21 additionally requires the exact authenticated actor/event and source row M53_T18. eligible_M53_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T18 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M53_T18_E234_actor_2_22

Binding M53_T18_E234_actor_2_22 additionally requires the exact authenticated actor/event and source row M53_T18. eligible_M53_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M53_T18 = true and self.current_state = "Settled" and self.resolved_target = "Settled" and self.expected_revision = self.subject_revision
```

## Operations

### M53_T01_E222_actor_1_0

Source row M53-T01; event E222; actor Source layer. Full guard: G53.1. Effects: Compute cost estimate per dimension. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T01_E222_actor_1_0

### M53_T02_E232_actor_2_1

Source row M53-T02; event E232; actor Quota gate. Full guard: G53.2, G53.3 for every applicable dimension. Effects: One SQLite transaction: decrement run budget, insert reservation; for shared-production-credential background work also an atomic Relay Redis reservation keyed by real quota identity, dimension and reset generation (D082/T1 8.5); operator work retains the server-evidence path without a background Redis reservation. Emission: E232. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T02_E232_actor_2_1

### M53_T03_E233_actor_2_2

Source row M53-T03; event E233; actor Quota gate. Full guard: G53.3 false for any dimension. Effects: Record hold reason and retry time; nothing dispatched. Emission: E233. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T03_E233_actor_2_2

### M53_T04_E229_actor_3_3

Source row M53-T04; event E229; actor Budget controller. Full guard: G53.2 false (command ceiling or run deadline). Effects: Record `CommandLimit`; unfinished work retained. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T04_E229_actor_3_3

### M53_T05_E229_actor_2_4

Source row M53-T05; event E229; actor Quota gate. Full guard: cross-host reservation store unavailable and caller is background. Effects: Shared-production-credential background work defers while its atomic Relay Redis reservation is unavailable; operator work retains M52 server-evidence admission and no background-store bypass is granted. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T05_E229_actor_2_4

### M53_T06_E224_actor_4_5

Source row M53-T06; event E224; actor Source adapter. Full guard: G53.4 and exact live owner at atomic before-send fence. Effects: Before any provider call, atomically consume reservation and commit Dispatched with immutable invocation fence, owner and original deadline; only that fenced worker may invoke once. Sending follows the committed fence, never precedes it. Emission: E224. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T06_E224_actor_4_5

### M53_T07_E442_actor_5_6

Source row M53-T07; event E442; actor Reservation clock. Full guard: Run ended; authoritative reservation store proves no before-send fence ever committed; owner fenced/gone so no later dispatch can occur. Effects: Expire/refund only the verified unconsumed reservation; missing or unreadable evidence does not prove absence. Emission: E442. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T07_E442_actor_5_6

### M53_T08_E225_actor_7_8

Source row M53-T08; event E225; actor Provider adapter. Full guard: response received (success or 304). Effects: Record actual complexity and server evidence. Emission: E231. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T08_E225_actor_7_8

### M53_T09_E228_actor_7_9

Source row M53-T09; event E228; actor Provider adapter. Full guard: an HTTP or GraphQL error response was received. Effects: A failed attempt still costs its request. Emission: E231 where headers exist; E235 on a rate limit. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T09_E228_actor_7_9

### M53_T10_E228_actor_4_10

Source row M53-T10; event E228; actor Source adapter. Full guard: no response: timeout, connection loss, process crash recovery. Effects: Keep the reservation charged. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T10_E228_actor_4_10

### M53_T11_E234_actor_2_11

Source row M53-T11; event E234; actor Quota gate. Full guard: none. Effects: Replace estimate with actual cost; release any excess. Emission: E234. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T11_E234_actor_2_11

### M53_T12_E234_actor_2_12

Source row M53-T12; event E234; actor Quota gate. Full guard: later server evidence (E231) or window change (E236) accounts for the request. Effects: Settle at the full estimated cost; never refund an uncertain request. Emission: E234. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T12_E234_actor_2_12

### M53_T13_E236_actor_8_13

Source row M53-T13; event E236; actor Quota clock. Full guard: reset generation changed. Effects: Drop the charge with the old window; record as uncertain in `source_attempts`. Emission: E234. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T13_E236_actor_8_13

### M53_T14_E224_actor_4_14

Source row M53-T14; event E224; actor Source adapter. Full guard: duplicate dispatch attempt. Effects: Refused; a retry needs a new reservation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T14_E224_actor_4_14

### M53_T14_E224_actor_4_15

Source row M53-T14; event E224; actor Source adapter. Full guard: duplicate dispatch attempt. Effects: Refused; a retry needs a new reservation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T14_E224_actor_4_15

### M53_T15_M53_internal_actor_9_16

Source row M53-T15; event M53-internal; actor Quota gate recovery. Full guard: Authoritative atomic reservation record proves unconsumed/no before-send fence and original owner cannot invoke late. Effects: As T07 only for proven unconsumed reservation; unknown fence/store remains charged and blocked for reconciliation, never refunded. Emission: E442. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T15_M53_internal_actor_9_16

### M53_T16_M53_internal_actor_9_17

Source row M53-T16; event M53-internal; actor Quota gate recovery. Full guard: Committed before-send fence, with or without send acknowledgement; no settled completion. Effects: Stay charged at full estimate; M31 reconciles Mutation. Crash before actual call is still uncertain unless final nonexecution is proved. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T16_M53_internal_actor_9_17

### M53_T17_E229_actor_2_18

Source row M53-T17; event E229; actor Quota gate. Full guard: current provisional D082/D083 policy binding or superseding owner override unresolved, mismatched or unknown. Effects: No shared-credential spend, including operator bypass; name missing policy. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T17_E229_actor_2_18

### M53_T18_E234_actor_2_19

Source row M53-T18; event E234; actor Quota gate. Full guard: exact settlement identity and content already recorded. Effects: Return recorded settlement; no second refund. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T18_E234_actor_2_19

### M53_T18_E234_actor_2_20

Source row M53-T18; event E234; actor Quota gate. Full guard: exact settlement identity and content already recorded. Effects: Return recorded settlement; no second refund. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T18_E234_actor_2_20

### M53_T18_E234_actor_2_21

Source row M53-T18; event E234; actor Quota gate. Full guard: exact settlement identity and content already recorded. Effects: Return recorded settlement; no second refund. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T18_E234_actor_2_21

### M53_T18_E234_actor_2_22

Source row M53-T18; event E234; actor Quota gate. Full guard: exact settlement identity and content already recorded. Effects: Return recorded settlement; no second refund. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M53_T18_E234_actor_2_22

## States

| State | Description |
|---|---|
| Proposed | Initial. Meaning and obligations defined by Transition decisions. |
| Reserved | Meaning and obligations defined by Transition decisions. |
| Refused | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Deferred | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Dispatched | Meaning and obligations defined by Transition decisions. |
| Expired | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Answered | Meaning and obligations defined by Transition decisions. |
| Uncertain | Meaning and obligations defined by Transition decisions. |
| Settled | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Proposed | M53_T01_E222_actor_1_0 | Qualified_M53_T01_E222_actor_1_0 | |
| Proposed | Reserved | M53_T02_E232_actor_2_1 | Qualified_M53_T02_E232_actor_2_1 | |
| Proposed | Refused | M53_T03_E233_actor_2_2 | Qualified_M53_T03_E233_actor_2_2 | |
| Proposed | Deferred | M53_T04_E229_actor_3_3 | Qualified_M53_T04_E229_actor_3_3 | |
| Proposed | Deferred | M53_T05_E229_actor_2_4 | Qualified_M53_T05_E229_actor_2_4 | |
| Reserved | Dispatched | M53_T06_E224_actor_4_5 | Qualified_M53_T06_E224_actor_4_5 | |
| Reserved | Expired | M53_T07_E442_actor_5_6 | Qualified_M53_T07_E442_actor_5_6 | |
| Dispatched | Answered | M53_T08_E225_actor_7_8 | Qualified_M53_T08_E225_actor_7_8 | |
| Dispatched | Answered | M53_T09_E228_actor_7_9 | Qualified_M53_T09_E228_actor_7_9 | |
| Dispatched | Uncertain | M53_T10_E228_actor_4_10 | Qualified_M53_T10_E228_actor_4_10 | |
| Answered | Settled | M53_T11_E234_actor_2_11 | Qualified_M53_T11_E234_actor_2_11 | |
| Uncertain | Settled | M53_T12_E234_actor_2_12 | Qualified_M53_T12_E234_actor_2_12 | |
| Uncertain | Settled | M53_T13_E236_actor_8_13 | Qualified_M53_T13_E236_actor_8_13 | |
| Reserved | Reserved | M53_T14_E224_actor_4_14 | Qualified_M53_T14_E224_actor_4_14 | |
| Dispatched | Dispatched | M53_T14_E224_actor_4_15 | Qualified_M53_T14_E224_actor_4_15 | |
| Reserved | Expired | M53_T15_M53_internal_actor_9_16 | Qualified_M53_T15_M53_internal_actor_9_16 | |
| Dispatched | Uncertain | M53_T16_M53_internal_actor_9_17 | Qualified_M53_T16_M53_internal_actor_9_17 | |
| Proposed | Deferred | M53_T17_E229_actor_2_18 | Qualified_M53_T17_E229_actor_2_18 | |
| Refused | Refused | M53_T18_E234_actor_2_19 | Qualified_M53_T18_E234_actor_2_19 | |
| Deferred | Deferred | M53_T18_E234_actor_2_20 | Qualified_M53_T18_E234_actor_2_20 | |
| Expired | Expired | M53_T18_E234_actor_2_21 | Qualified_M53_T18_E234_actor_2_21 | |
| Settled | Settled | M53_T18_E234_actor_2_22 | Qualified_M53_T18_E234_actor_2_22 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082/D083/D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 18 source decision rows, 9 states and 23 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Source layer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Quota gate; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Budget controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Source adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Reservation clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Provider adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Quota clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Quota gate recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
