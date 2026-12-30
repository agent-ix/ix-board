---
id: M48-ClosureFinalized
title: "Original closure attempt finalized"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M48-ClosureFinalized] Original closure attempt finalized

The Board commit ending this exact closure attempt names its final case and tracker dispositions. The protected decision may verify an existing early close and carries the source receipt as evidence. The required `clock_record_ref` identifies the durable clock decision, which accounts for zero or more configured, matching original timers. Only a verified matching armed instance receives a cancellation. Replay preserves the phase, scope and clock decision.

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
