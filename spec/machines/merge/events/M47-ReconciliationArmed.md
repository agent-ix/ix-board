---
id: M47-ReconciliationArmed
title: "Original merge reconciliation clock armed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-ReconciliationArmed] Original merge reconciliation clock armed

M47 projects the independently read original M31 uncertainty clock and matching M14 duty scoped to the same original allocated attempt. It is issued once on durable first uncertain custody or idempotent exact original readback, including lost dispatch observation. Raw or unrelated E008 does not arm it. Late evidence or a replacement generation cannot reset its original deadline. The [M47-MergeClockProjection](ix://agent-ix/ix-board/M47-MergeClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

This is a Board-local typed design projection. It adds no numbered source subscription or write authority at a source owner.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| clock_instance | String | 1..1 | |
| clock_issuer | String | 1..1 | |
| clock_domain | String | 1..1 | |
| policy_revision | String | 1..1 | |
| absolute_deadline | Timestamp | 1..1 | |
| scope_revision | String | 1..1 | |
| candidate | JsonObject | 1..1 | |
| intent | JsonObject | 1..1 | |
| attempt | JsonObject | 1..1 | |
| original_duty | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "clock_instance",
    "clock_issuer",
    "clock_domain",
    "policy_revision",
    "absolute_deadline",
    "scope_revision",
    "candidate",
    "intent",
    "attempt",
    "original_duty"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "clock_instance": {
      "type": "string",
      "minLength": 1
    },
    "clock_issuer": {
      "type": "string",
      "minLength": 1
    },
    "clock_domain": {
      "type": "string",
      "minLength": 1
    },
    "policy_revision": {
      "type": "string",
      "minLength": 1
    },
    "absolute_deadline": {
      "type": "string",
      "format": "date-time"
    },
    "scope_revision": {
      "type": "string",
      "minLength": 1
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
    "original_duty": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
