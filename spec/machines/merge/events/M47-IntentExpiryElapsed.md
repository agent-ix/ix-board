---
id: M47-IntentExpiryElapsed
title: "Original merge authorization deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-IntentExpiryElapsed] Original merge authorization deadline elapsed

Only the original registered M47 authorization clock issuer may publish this elapsed observation under the original E198 arm. Compare candidate, intent, clock instance, issuer, domain, policy revision and absolute deadline. Independently verify observed_at in that domain at or after the original deadline. This is time evidence only. A business lapse requires separate current exact M31 final nonapplication and exclusion before E423 can be written.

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
| original_arm | JsonObject | 1..1 | |
| observed_at | Timestamp | 1..1 | |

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
    "original_arm",
    "observed_at"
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
    "original_arm": {
      "type": "object",
      "minProperties": 1
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "additionalProperties": false
}
```
