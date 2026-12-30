---
id: M12-ReleaseQualified
title: "Assignment release qualified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-ReleaseQualified] Assignment release qualified

This local projection binds the original authoritative M49 release to the same Assignment, exact order revision and complete set of closed member epochs. Compare independently verified custody and original effect dispositions, including any unresolved or retained duties. An E208 capacity observation can cite the original result but cannot establish release.

This is a Board-local evidence projection with no numbered catalogue allocation. The owning reader verifies exact identity, issuer and causal evidence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| order_revision | String | 1..1 | |
| release_receipt_ref | String | 1..1 | |
| closed_epochs_ref | String | 1..1 | |
| custody_disposition_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "assignment_ref",
    "order_revision",
    "release_receipt_ref",
    "closed_epochs_ref",
    "custody_disposition_ref"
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
    "release_receipt_ref": {
      "type": "string",
      "minLength": 1
    },
    "closed_epochs_ref": {
      "type": "string",
      "minLength": 1
    },
    "custody_disposition_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
