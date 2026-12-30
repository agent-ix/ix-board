---
id: M47-AuthorizationClockArmed
title: "Merge authorization clock armed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-AuthorizationClockArmed] Merge authorization clock armed

M47 projects one clock from the exact protected original E198 authorization commit and its declared issuer/domain. Bind the original governing expiry policy and absolute deadline to that immutable intent. A raw unrelated E198 or reservation replacement cannot arm or rearm it. The [M47-MergeClockProjection](ix://agent-ix/ix-board/M47-MergeClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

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
| authorization_commit | JsonObject | 1..1 | |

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
    "authorization_commit"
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
    "authorization_commit": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
