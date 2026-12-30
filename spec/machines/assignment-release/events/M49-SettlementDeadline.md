---
id: M49-SettlementDeadline
title: "Board settlement deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M49-SettlementDeadline] Board settlement deadline elapsed

A Board clock observation tied to the exact release epoch and sealed deadline for the current step. It identifies the current owner and missing proof when available. Elapsed time establishes neither custody release nor free capacity. A replaced or replayed deadline has no effect.

The issuer is Board clock through the release controller. The occurrence is the original common-envelope Timestamp. This is an owning machine input without a numbered event code or public wire contract.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| subject_ref | String | 1..1 | |
| subject_revision | String | 1..1 | |
| clock_ref | String | 1..1 | |
| clock_revision | String | 1..1 | |
| deadline_at | Timestamp | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "subject_ref",
    "subject_revision",
    "clock_ref",
    "clock_revision",
    "deadline_at"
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
    "clock_ref": {
      "type": "string",
      "minLength": 1
    },
    "clock_revision": {
      "type": "string",
      "minLength": 1
    },
    "deadline_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "additionalProperties": false
}
```
