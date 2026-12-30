---
id: m31_m14_custody_readback
title: M31 acceptance of original M14 reconciliation custody
type: event
object: event
---
# [m31_m14_custody_readback] M31 acceptance of original M14 reconciliation custody

The protected M31 controller records this local receipt only after accepting the exact M14 independent claim and named custody on the original protected effect. M14 reads the original receipt as evidence of that handoff. The event does not create another claim, settle the original obligation or authorize a new provider mutation. A missing or mismatched receipt keeps the original owner's custody; a later E009 must correlate to the accepted read claim and original effect.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| intent_ref | String | 1..1 | |
| attempt_ref | String | 1..1 | |
| lookup_ref | String | 1..1 | |
| obligation_ref | String | 1..1 | |
| claim_ref | String | 1..1 | |
| assignment_epoch | String | 1..1 | |
| claim_ordinal | String | 1..1 | |
| budget_revision | String | 1..1 | |
| independent_principal_ref | String | 1..1 | |
| custodian_ref | String | 1..1 | |
| case_cut_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "record_id",
    "intent_ref",
    "attempt_ref",
    "lookup_ref",
    "obligation_ref",
    "claim_ref",
    "assignment_epoch",
    "claim_ordinal",
    "budget_revision",
    "independent_principal_ref",
    "custodian_ref",
    "case_cut_ref",
    "deadline_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "record_id": {
      "type": "string",
      "minLength": 1,
      "description": "Stable original custody acceptance"
    },
    "intent_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original protected effect intent"
    },
    "attempt_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original provider invocation attempt"
    },
    "lookup_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Provider-supported readback lookup fixed before invocation"
    },
    "obligation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "M14 original obligation instance"
    },
    "claim_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original authenticated E086 claim"
    },
    "assignment_epoch": {
      "type": "string",
      "minLength": 1,
      "description": "Exact protected case assignment epoch"
    },
    "claim_ordinal": {
      "type": "string",
      "minLength": 1,
      "description": "Ordinal bound by the original M14 claim and budget"
    },
    "budget_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Exact owning policy and budget revision"
    },
    "independent_principal_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Authenticated principal distinct from original mutation owner"
    },
    "custodian_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Named M31 custodian of the original operation"
    },
    "case_cut_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original protected case revision, exact role/task kind and case of that kind"
    },
    "deadline_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Persisted original M14 deadline and clock domain"
    }
  },
  "additionalProperties": false
}
```
