---
id: m32_read_observation
title: "M32 read observation"
type: event
object: event
---
# [m32_read_observation] M32 read observation

Internal trigger reference into the exact authenticated owning ledger for [M32](machine_m32.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Original source adapter. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m32_t10_reconciling_1_1 requires IndependentProviderReadUnreadable.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| occurrence_ref | String | 1..1 | |
| claim_ref | String | 1..1 | |
| source_ref | String | 1..1 | |
| read_owner_ref | String | 1..1 | |
| reason_ref | String | 1..1 | |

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
    "occurrence_ref",
    "claim_ref",
    "source_ref",
    "read_owner_ref",
    "reason_ref"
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
    "occurrence_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original independent reconciliation occurrence"
    },
    "claim_ref": {
      "type": "string",
      "minLength": 1,
      "description": "E086 exact independent read authorization"
    },
    "source_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original attempted source instance and revision"
    },
    "read_owner_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact independent reader"
    },
    "reason_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Typed unreadable evidence distinction"
    }
  },
  "additionalProperties": false
}
```
