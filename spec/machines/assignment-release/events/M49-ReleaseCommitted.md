---
id: M49-ReleaseCommitted
title: "Exact assignment member release committed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M49-ReleaseCommitted] Exact assignment member release committed

The authoritative compare-and-commit writes the original assignment member release and its independent custody disposition for this exact case and epoch. It references the prior settlement-step clock and the newly sealed capacity-accounting clock. The same record applies with or without a tracker projection. Readback or replay cannot start a second deadline.

This is a Board-local committed result. It has no numbered catalogue allocation or public wire contract. Its occurrence projects the original common-envelope Timestamp; the owning reader compares the exact clock and authority in its referenced record.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| attempt_ref | String | 1..1 | |
| attempt_revision | String | 1..1 | |
| scope_ref | String | 1..1 | |
| clock_record_ref | String | 1..1 | |
| evidence_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "attempt_ref",
    "attempt_revision",
    "scope_ref",
    "clock_record_ref",
    "evidence_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "attempt_ref": {
      "type": "string",
      "minLength": 1
    },
    "attempt_revision": {
      "type": "string",
      "minLength": 1
    },
    "scope_ref": {
      "type": "string",
      "minLength": 1
    },
    "clock_record_ref": {
      "type": "string",
      "minLength": 1
    },
    "evidence_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
