---
id: M47-MergeDutyArmed
title: "Merge duty clock armed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-MergeDutyArmed] Merge duty clock armed

M47 projects only the exact configured original current M14 merge duty and its independent timer readback. An unconfigured duty policy or unrelated E198 grants no timer. The original clock is scoped to this duty, separate from the M31 attempt. The [M47-MergeClockProjection](ix://agent-ix/ix-board/M47-MergeClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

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
    "original_duty": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
