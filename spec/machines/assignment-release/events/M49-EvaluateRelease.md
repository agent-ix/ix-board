---
id: M49-EvaluateRelease
title: "Board release evidence evaluation"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M49-EvaluateRelease] Board release evidence evaluation

Internal evaluation of exactly one assignment, current release epoch, case and named step. It resolves current case outcome, custody, prior step and original owner receipts. Provider facts remain with their original issuer and are joined by exact record reference. A local evaluation cannot create a second provider effect or a second E428. The current evidence and step scope must still match at the authoritative commit.

The issuer is Board release controller. The occurrence is the original common-envelope Timestamp. This is an owning machine input without a numbered event code or public wire contract.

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
