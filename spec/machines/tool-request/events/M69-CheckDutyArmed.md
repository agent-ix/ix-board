---
id: M69-CheckDutyArmed
title: "Original feature-check timer confirmed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M69-CheckDutyArmed] Original feature-check timer confirmed

An independently verified M68 duty has an actual configured timer for this exact feature request and delivered revision. The current authoritative record identifies the scope, owner rule revision, original timer, start and deadline. Receipt from E274 binds the duty without itself proving a timer. An unset or unreadable policy creates no timer instance and does not hold the feature decision.

This is a machine-local readback through the exact owning schedule authority. Its occurrence projects the original scoped event or committed readback time. It does not allocate a numbered event or provider operation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| request_ref | String | 1..1 | |
| request_revision | String | 1..1 | |
| delivered_revision | String | 1..1 | |
| duty_ref | String | 1..1 | |
| clock_record_ref | String | 1..1 | |
| authority_record_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "request_ref",
    "request_revision",
    "delivered_revision",
    "duty_ref",
    "clock_record_ref",
    "authority_record_ref"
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
    "delivered_revision": {
      "type": "string",
      "minLength": 1
    },
    "duty_ref": {
      "type": "string",
      "minLength": 1
    },
    "clock_record_ref": {
      "type": "string",
      "minLength": 1
    },
    "authority_record_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
