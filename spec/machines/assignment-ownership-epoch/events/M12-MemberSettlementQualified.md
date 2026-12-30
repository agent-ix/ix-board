---
id: M12-MemberSettlementQualified
title: "Assignment member settlement qualified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-MemberSettlementQualified] Assignment member settlement qualified

The owner of the declared case supplies the exact durable settlement disposition for this assignment, order revision, case and member epoch. Reference the pinned role and task kind definitions and their revisions. Independently read M49's exact custody disposition and the original effect dispositions. For an applicable Change, the original E049 may be cited as additional case evidence. It supplies no standalone settlement authority, and other kinds require no tracker ticket or E049.

This is a Board-local evidence projection with no numbered catalogue allocation. The owning reader verifies exact identity, issuer and causal evidence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| order_revision | String | 1..1 | |
| case_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| role_definition | String | 1..1 | |
| role_definition_revision | String | 1..1 | |
| task_kind_definition | String | 1..1 | |
| task_kind_definition_revision | String | 1..1 | |
| member_epoch | String | 1..1 | |
| case_owner_authority_ref | String | 1..1 | |
| settlement_receipt_ref | String | 1..1 | |
| custody_disposition_ref | String | 1..1 | |
| effect_disposition_ref | String | 1..1 | |
| change_return_ref | String | 0..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "assignment_ref",
    "order_revision",
    "case_ref",
    "case_revision",
    "role_definition",
    "role_definition_revision",
    "task_kind_definition",
    "task_kind_definition_revision",
    "member_epoch",
    "case_owner_authority_ref",
    "settlement_receipt_ref",
    "custody_disposition_ref",
    "effect_disposition_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "assignment_ref": {
      "type": "string",
      "minLength": 1
    },
    "order_revision": {
      "type": "string",
      "minLength": 1
    },
    "case_ref": {
      "type": "string",
      "minLength": 1
    },
    "case_revision": {
      "type": "string",
      "minLength": 1
    },
    "role_definition": {
      "type": "string",
      "minLength": 1
    },
    "role_definition_revision": {
      "type": "string",
      "minLength": 1
    },
    "task_kind_definition": {
      "type": "string",
      "minLength": 1
    },
    "task_kind_definition_revision": {
      "type": "string",
      "minLength": 1
    },
    "member_epoch": {
      "type": "string",
      "minLength": 1
    },
    "case_owner_authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "settlement_receipt_ref": {
      "type": "string",
      "minLength": 1
    },
    "custody_disposition_ref": {
      "type": "string",
      "minLength": 1
    },
    "effect_disposition_ref": {
      "type": "string",
      "minLength": 1
    },
    "change_return_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
