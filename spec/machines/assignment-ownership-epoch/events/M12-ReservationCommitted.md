---
id: M12-ReservationCommitted
title: "Assignment reservation committed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-ReservationCommitted] Assignment reservation committed

This local clock anchor refers to one original authoritative Board reservation commit and its exact lookup, revision and configured deadline. When a deadline is configured, the anchor exists whether the numbered E072 projection applies. An unset deadline, reservation request or unresolved write supplies no running clock.

This is a Board-local evidence projection with no numbered catalogue allocation. The owning reader verifies exact identity, issuer and causal evidence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| reservation_ref | String | 1..1 | |
| reservation_revision | String | 1..1 | |
| original_lookup | String | 1..1 | |
| commit_receipt_ref | String | 1..1 | |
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
    "commit_receipt_ref",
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
    "commit_receipt_ref": {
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
