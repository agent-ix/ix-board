---
id: M69-FeatureDecision
title: "Feature decision evaluation"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M69-FeatureDecision] Feature decision evaluation

An exact owner-qualified input from the current feature request, case and linked delivery record. The Board evaluator compares a named decision step, expected request revision, named duty or assessment when applicable, and original immutable evidence before it may commit any new result. Checked provider facts remain with their original issuers. This local event does not allocate a numbered catalogue event or authorize a new provider write.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| request_ref | String | 1..1 |  |
| request_revision | String | 1..1 |  |
| evaluation_step | String | 1..1 |  |
| evidence_snapshot | JsonObject | 1..1 |  |

## Owning binding

| Binding | Value |
|---|---|
| Source issuer | Board feature owner or verified decision authority for the named step |
| Subject | `work_request` |

The occurrence expresses the shared envelope's original Timestamp. The verified owner and original causal evidence retain their identity across a replay. This input is local to the owning machine and carries no numbered subscription or external effect.

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "request_ref",
    "request_revision",
    "evaluation_step",
    "evidence_snapshot"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "request_ref": {
      "type": "string",
      "minLength": 1
    },
    "request_revision": {
      "type": "string",
      "minLength": 1
    },
    "evaluation_step": {
      "type": "string",
      "minLength": 1
    },
    "evidence_snapshot": {
      "type": "object",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
