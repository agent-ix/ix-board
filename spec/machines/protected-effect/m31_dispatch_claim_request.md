---
id: m31_dispatch_claim_request
title: "Exact adapter pre-call claim request"
type: event
object: event
---
# [m31_dispatch_claim_request] Exact adapter pre-call claim request

The designated provider adapter compares and durably spends the one-use admission on this request. Expiry and claim compare in the same protected store. An E005 delivery is never this request.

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
| adapter_admission_ref | String | 1..1 | |
| original_attempt_ref | String | 1..1 | |
| designated_provider_ref | String | 1..1 | |
| claim_store_revision | String | 1..1 | |
| provider_recovery_lookup_ref | String | 1..1 | |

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
    "adapter_admission_ref",
    "original_attempt_ref",
    "designated_provider_ref",
    "claim_store_revision",
    "provider_recovery_lookup_ref"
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
    "adapter_admission_ref": {
      "type": "string",
      "minLength": 1
    },
    "original_attempt_ref": {
      "type": "string",
      "minLength": 1
    },
    "designated_provider_ref": {
      "type": "string",
      "minLength": 1
    },
    "claim_store_revision": {
      "type": "string",
      "minLength": 1
    },
    "provider_recovery_lookup_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
