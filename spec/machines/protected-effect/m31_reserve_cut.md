---
id: m31_reserve_cut
title: "Protected reservation compare request"
type: event
object: event
---
# [m31_reserve_cut] Protected reservation compare request

The authenticated Board case controller reads the current authorized proposal. Only its successful compare can write the reservation and E391 outbox. This local request conveys no provider permission.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| authority_ref | String | 1..1 | |
| first_e160_ref | String | 1..1 | |
| e004_authority_ref | String | 1..1 | |
| authorization_cut_ref | String | 1..1 | |
| original_intent_ref | String | 1..1 | |
| conflict_key | String | 1..1 | |
| idempotency_key | String | 1..1 | |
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
    "e004_authority_ref",
    "authorization_cut_ref",
    "original_intent_ref",
    "conflict_key",
    "idempotency_key",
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
    "e004_authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "authorization_cut_ref": {
      "type": "string",
      "minLength": 1
    },
    "original_intent_ref": {
      "type": "string",
      "minLength": 1
    },
    "conflict_key": {
      "type": "string",
      "minLength": 1
    },
    "idempotency_key": {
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
