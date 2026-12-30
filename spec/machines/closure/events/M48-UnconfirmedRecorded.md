---
id: M48-UnconfirmedRecorded
title: "Original closure uncertainty recorded"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M48-UnconfirmedRecorded] Original closure uncertainty recorded

The Board commit first entering CloseUnconfirmed records the exact original protected intent, provider attempt lookup, case, ticket, state revision and cause. An original qualifying Runtime interruption or provider uncertainty can cause this commit. The required `clock_record_ref` names the durable projection decision for the unconfirmed-age policy. It records the exact original armed instance when configured, explicitly no instance when the policy is unset, or the owning unresolved policy observation. The committed state result is available in every case, and only a verified configured result can arm a timer. Replay returns the same phase and clock decision.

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
