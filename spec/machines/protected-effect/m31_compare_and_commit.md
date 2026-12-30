---
id: m31_compare_and_commit
title: "M31 compare-and-commit"
type: event
object: event
---
# [m31_compare_and_commit] M31 compare-and-commit

Internal trigger reference into the exact authenticated owning ledger for [M31](machine_m31.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m31_t19_verified_1_1 requires ReceiptOriginalE160AndReservedCaseStillCurrent.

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
| reservation_ref | String | 1..1 | |
| dispatch_claim_ref | String | 1..1 | |
| exact_receipt_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| transition_id | String | 1..1 | |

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
    "reservation_ref",
    "dispatch_claim_ref",
    "exact_receipt_ref",
    "case_revision",
    "transition_id"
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
    "reservation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E391 owner reservation and contention key"
    },
    "dispatch_claim_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original adapter T10 claim"
    },
    "exact_receipt_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Authoritative provider receipt"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Authorized case revision compared before commit"
    },
    "transition_id": {
      "type": "string",
      "minLength": 1,
      "description": "Exact Board-selected move"
    }
  },
  "additionalProperties": false
}
```
