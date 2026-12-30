---
id: M12-ReservationSettled
title: "Assignment reservation settled"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-ReservationSettled] Assignment reservation settled

This local clock cancellation reads the original durable Board joint assignment commit or the qualified final unused withdrawal for this exact reservation and deadline. It applies independently of any E073 or E078 publication. Keep the original clock and lookup identity for replay.

This is a Board-local evidence projection with no numbered catalogue allocation. The owning reader verifies exact identity, issuer and causal evidence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| reservation_ref | String | 1..1 | |
| reservation_revision | String | 1..1 | |
| original_lookup | String | 1..1 | |
| settlement_receipt_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "reservation_ref",
    "reservation_revision",
    "original_lookup",
    "settlement_receipt_ref",
    "deadline_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "reservation_ref": {
      "type": "string",
      "minLength": 1
    },
    "reservation_revision": {
      "type": "string",
      "minLength": 1
    },
    "original_lookup": {
      "type": "string",
      "minLength": 1
    },
    "settlement_receipt_ref": {
      "type": "string",
      "minLength": 1
    },
    "deadline_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
