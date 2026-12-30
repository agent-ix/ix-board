---
id: M46-FindingVerificationArmed
title: "Finding verification clock armed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M46-FindingVerificationArmed] Finding verification clock armed

After the exact E194 for the current proposal commits AwaitingVerification, M46 projects the original configured M14 verification timer from its owning readback. A reused receipt, read or StillOpen cannot reset it. Later requests preserve the outstanding clock's original age and deadline unless an authentic and separately authorized M14 clock operation applies. The [M46-FindingClockProjection](ix://agent-ix/ix-board/M46-FindingClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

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
| proposal_revision | String | 1..1 | |
| original_verification | JsonObject | 1..1 | |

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
    "proposal_revision",
    "original_verification"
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
    "proposal_revision": {
      "type": "string",
      "minLength": 1
    },
    "original_verification": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
