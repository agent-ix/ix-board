---
id: m31_dispatch_claim_readback
title: "Durable original dispatch claim"
type: event
object: event
---
# [m31_dispatch_claim_readback] Durable original dispatch claim

The owning adapter issues this local readback only after the protected one-use claim is durable, before provider invocation becomes possible. It supplies the original readback recovery clock and no additional invocation.

For a merge, `spend_receipt_ref` resolves the original protected claim and its exact admission, E004/intent/E198/protected E199 decision and M47-MergeGuardEvidence cut, including the source revisions/fences actually compared. The authenticated `authority_ref`/`owner_revision` establish this readback's owner record. Join `first_e160_ref`, `reservation_ref`, `original_attempt_ref` and `provider_recovery_lookup_ref` to that same spend; a foreign or unresolved join cannot establish a usable claim. Replay or reply loss returns this original readback, never a second invocation. Later evidence withdrawal does not erase the compared cut, prove nonapplication or release its possibly dispatched custody.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| authority_ref | String | 1..1 | |
| first_e160_ref | String | 1..1 | |
| reservation_ref | String | 1..1 | |
| original_attempt_ref | String | 1..1 | |
| spend_receipt_ref | String | 1..1 | |
| provider_recovery_lookup_ref | String | 1..1 | |
| original_deadline_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "record_id",
    "subject_ref",
    "owner_revision",
    "authority_ref",
    "first_e160_ref",
    "reservation_ref",
    "original_attempt_ref",
    "spend_receipt_ref",
    "provider_recovery_lookup_ref",
    "original_deadline_ref"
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
    "owner_revision": {
      "type": "string",
      "minLength": 1
    },
    "authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "first_e160_ref": {
      "type": "string",
      "minLength": 1
    },
    "reservation_ref": {
      "type": "string",
      "minLength": 1
    },
    "original_attempt_ref": {
      "type": "string",
      "minLength": 1
    },
    "spend_receipt_ref": {
      "type": "string",
      "minLength": 1
    },
    "provider_recovery_lookup_ref": {
      "type": "string",
      "minLength": 1
    },
    "original_deadline_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
