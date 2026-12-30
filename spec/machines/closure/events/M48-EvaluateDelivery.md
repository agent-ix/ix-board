---
id: M48-EvaluateDelivery
title: "Board closure evidence evaluation"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M48-EvaluateDelivery] Board closure evidence evaluation

Internal evaluation of one existing closure attempt, exact ticket, owning case revision and expected artifact set. The evidence snapshot retains the original plan, frozen candidate, GitHub target and Linear receipts as applicable. The selector distinguishes attempted checks from positively validated facts. Work returned to the case owner or M31 remains attributed to its original record. This event is local to the protected decision and creates no public subscription.

The issuer is Board closure controller. The occurrence is the original common-envelope Timestamp. This is an owning machine input without a numbered event code or public wire contract.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| subject_ref | String | 1..1 | |
| subject_revision | String | 1..1 | |
| evidence_snapshot | JsonObject | 1..1 | |
| step | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "subject_ref",
    "subject_revision",
    "evidence_snapshot",
    "step"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "subject_ref": {
      "type": "string",
      "minLength": 1
    },
    "subject_revision": {
      "type": "string",
      "minLength": 1
    },
    "evidence_snapshot": {
      "type": "object",
      "minProperties": 1
    },
    "step": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
