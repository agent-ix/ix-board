---
id: m31_reserve_decision
title: "M31 reserve decision"
type: event
object: event
---
# [m31_reserve_decision] M31 reserve decision

Internal trigger reference into the exact authenticated owning ledger for [M31](machine_m31.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board case controller. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m31_t05_authorized_1_1 requires ReservationConflictOrStaleCase.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| first_e160_ref | String | 1..1 | |
| intent_ref | String | 1..1 | |
| attempt_id | String | 1..1 | |
| conflict_key | String | 1..1 | |
| case_revision | String | 1..1 | |
| decision_reason | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "record_id",
    "subject_ref",
    "authority_ref",
    "owner_revision",
    "first_e160_ref",
    "intent_ref",
    "attempt_id",
    "conflict_key",
    "case_revision",
    "decision_reason"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "record_id": {
      "type": "string",
      "minLength": 1
    },
    "subject_ref": {
      "type": "string",
      "minLength": 1
    },
    "authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "owner_revision": {
      "type": "string",
      "minLength": 1
    },
    "evidence_refs": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      },
      "uniqueItems": true
    },
    "first_e160_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original role attempt"
    },
    "intent_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original intent"
    },
    "attempt_id": {
      "type": "string",
      "minLength": 1,
      "description": "Same provider attempt"
    },
    "conflict_key": {
      "type": "string",
      "minLength": 1,
      "description": "Protected key compared"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Exact comparison revision"
    },
    "decision_reason": {
      "type": "string",
      "minLength": 1,
      "description": "conflict_occupied or stale_revision"
    }
  },
  "additionalProperties": false
}
```
