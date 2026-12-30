---
id: M69-CheckDutySettled
title: "Original feature-check duty clock disposition"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M69-CheckDutySettled] Original feature-check duty clock disposition

An independent M68 authoritative readback records the exact same duty and its durable accepted, waived or otherwise qualified terminal disposition. The local record carries the current request and delivered revision that owned the duty, the original M68 decision and its exact matching prior clock record. An actual earlier eligible timer may be retired once, including after feature closure. Only duties with a matching configured timer have this readback. A provider receipt, including original E276 alone, cannot substitute for M68's qualified result.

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
