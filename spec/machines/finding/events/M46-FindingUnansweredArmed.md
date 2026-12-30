---
id: M46-FindingUnansweredArmed
title: "Finding unanswered clock armed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M46-FindingUnansweredArmed] Finding unanswered clock armed

After the exact E192 finding and complete M45 original review inventory commit Open, M46 projects the originally issued M14 unanswered duty's clock. It binds that qualified finding admission, policy revision and exact M14 source. A staged E192, read receipt, repeated delivery or proposal does not arm or rearm it. An unset duration produces no timer. The [M46-FindingClockProjection](ix://agent-ix/ix-board/M46-FindingClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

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
| finding | JsonObject | 1..1 | |
| review | JsonObject | 1..1 | |
| original_admission | JsonObject | 1..1 | |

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
    "finding",
    "review",
    "original_admission"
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
    "finding": {
      "type": "object",
      "minProperties": 1
    },
    "review": {
      "type": "object",
      "minProperties": 1
    },
    "original_admission": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
