---
id: M47-MergeClockSettled
title: "Exact committed merge clock settlement"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-MergeClockSettled] Exact committed merge clock settlement

M47 projects one matching originally armed clock after a durable exact qualified settlement. Verified M31 dispatch closes only the authorization interval and a separate matching M14 duty when M14 actually settles it. For unused-intent closure require the current compare-and-fence with independent M31 final nonapplication. For original reconciliation require durable M31 final provider merge or final no-effect of the same attempt. Merge-duty cancellation also requires the exact M14 disposition. Compare original clock kind, instance, policy, scope, record and exact provider coordinates. Raw E005/E200/E009/E201/E423/E424, unverified finality, stale scope or another attempt cannot cancel a clock. The [M47-MergeClockProjection](ix://agent-ix/ix-board/M47-MergeClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

This is a Board-local typed design projection. It adds no numbered source subscription or write authority at a source owner.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| clock_kind | String | 1..1 | |
| clock_instance | String | 1..1 | |
| clock_issuer | String | 1..1 | |
| policy_revision | String | 1..1 | |
| scope_revision | String | 1..1 | |
| original_arm | JsonObject | 1..1 | |
| settlement_record | JsonObject | 1..1 | |
| candidate | JsonObject | 1..1 | |
| intent | JsonObject | 1..1 | |
| attempt | JsonObject | 0..1 | |
| outcome | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "clock_kind",
    "clock_instance",
    "clock_issuer",
    "policy_revision",
    "scope_revision",
    "original_arm",
    "settlement_record",
    "candidate",
    "intent",
    "outcome"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "clock_kind": {
      "type": "string",
      "enum": [
        "authorization_expiry",
        "merge_duty",
        "reconciliation"
      ]
    },
    "clock_instance": {
      "type": "string",
      "minLength": 1
    },
    "clock_issuer": {
      "type": "string",
      "minLength": 1
    },
    "policy_revision": {
      "type": "string",
      "minLength": 1
    },
    "scope_revision": {
      "type": "string",
      "minLength": 1
    },
    "original_arm": {
      "type": "object",
      "minProperties": 1
    },
    "settlement_record": {
      "type": "object",
      "minProperties": 1
    },
    "candidate": {
      "type": "object",
      "minProperties": 1
    },
    "intent": {
      "type": "object",
      "minProperties": 1
    },
    "attempt": {
      "type": "object",
      "minProperties": 1
    },
    "outcome": {
      "type": "string",
      "enum": [
        "dispatch_committed",
        "unused_intent_closed",
        "provider_merged",
        "provider_final_no_effect",
        "obligation_disposition_committed"
      ]
    }
  },
  "oneOf": [
    {
      "properties": {
        "clock_kind": {
          "const": "authorization_expiry"
        },
        "outcome": {
          "enum": [
            "dispatch_committed",
            "unused_intent_closed",
            "provider_merged",
            "provider_final_no_effect"
          ]
        }
      }
    },
    {
      "properties": {
        "clock_kind": {
          "const": "merge_duty"
        },
        "outcome": {
          "enum": [
            "dispatch_committed",
            "unused_intent_closed",
            "provider_merged",
            "provider_final_no_effect",
            "obligation_disposition_committed"
          ]
        }
      }
    },
    {
      "properties": {
        "clock_kind": {
          "const": "reconciliation"
        },
        "outcome": {
          "enum": [
            "provider_merged",
            "provider_final_no_effect"
          ]
        }
      },
      "required": [
        "attempt"
      ]
    }
  ],
  "additionalProperties": false
}
```
