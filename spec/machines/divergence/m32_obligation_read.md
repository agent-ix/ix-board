---
id: m32_obligation_read
title: "M32 obligation read"
type: event
object: event
---
# [m32_obligation_read] M32 obligation read

Internal trigger reference into the exact authenticated owning ledger for [M32](machine_m32.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m32_t25_closed_2_1 requires ProtectedInvestigationDutyStillLiveOnExactCut.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| obligation_ref | String | 1..1 | |
| occurrence_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| assignment_epoch | String | 1..1 | |
| custody_owner_ref | String | 1..1 | |
| missing_source_ref | String | 1..1 | |
| owner_deadline_ref | String | 1..1 | |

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
    "obligation_ref",
    "occurrence_ref",
    "case_revision",
    "assignment_epoch",
    "custody_owner_ref",
    "missing_source_ref",
    "owner_deadline_ref"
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
    "obligation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact active M14 original InvestigateSource membership"
    },
    "occurrence_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original closed inquiry occurrence"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Current sealed Stop case revision"
    },
    "assignment_epoch": {
      "type": "string",
      "minLength": 1,
      "description": "Original applicable epoch"
    },
    "custody_owner_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Active accountable custody owner"
    },
    "missing_source_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact unresolved source and revision"
    },
    "owner_deadline_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Separate future M14 deadline; no wait required to read it"
    }
  },
  "additionalProperties": false
}
```
