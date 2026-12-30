---
id: m31_admission_decision
title: "M31 admission decision"
type: event
object: event
---
# [m31_admission_decision] M31 admission decision

Internal trigger reference into the exact authenticated owning ledger for [M31](machine_m31.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board case controller. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m31_t08_reserved_1_1 requires NoDispatchClaimForUnverifiedActor.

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
| attempt_id | String | 1..1 | |
| case_revision | String | 1..1 | |
| no_dispatch_proof | String | 1..1 | |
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
    "reservation_ref",
    "attempt_id",
    "case_revision",
    "no_dispatch_proof",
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
    "reservation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E391 and immutable admission scope"
    },
    "attempt_id": {
      "type": "string",
      "minLength": 1,
      "description": "Same provider attempt"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Protected comparison cut"
    },
    "no_dispatch_proof": {
      "type": "string",
      "minLength": 1,
      "description": "Original complete claim-store compare"
    },
    "decision_reason": {
      "type": "string",
      "minLength": 1,
      "description": "grant_fenced or authority_unverified"
    }
  },
  "additionalProperties": false
}
```
