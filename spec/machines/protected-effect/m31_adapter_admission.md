---
id: m31_adapter_admission
title: "M31 AdapterAdmission"
type: event
object: event
---
# [m31_adapter_admission] M31 AdapterAdmission

Internal trigger reference into the exact authenticated owning ledger for [M31](machine_m31.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Designated provider adapter. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m31_t07_reserved_1_1 requires ExactE391OriginalE160E004ActiveGrantAndUnusedAdmission.

For a merge, `authorization_ref` resolves the exact original E004 and its intent's original M47 E198/protected E199 decision. `evidence_refs` must resolve that E199 owner decision and the immutable `M47-ConditionalMergeEffect.qualified_guard_snapshot` defined by M47-MergeGuardEvidence, including the independently policy/M70-derived method set and all owner revisions/fences. `authority_ref`/`owner_revision` authenticate this admission's actual owner record; they do not replace the member revision map. Independently qualify the cut at admission and retain the exact original case, intent, reservation, attempt, target and argument join for T10's protected currentness comparison. A missing/foreign/unreadable reference or changed evidence holds with zero fresh calls. This is an owner-record join through existing references, not a new E198/E199 wire shape.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assignment_scope_ref | String | 1..1 | |
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| first_e160_ref | String | 1..1 | |
| authorization_ref | String | 1..1 | |
| reservation_ref | String | 1..1 | |
| intent_ref | String | 1..1 | |
| attempt_id | String | 1..1 | |
| case_revision | String | 1..1 | |
| assignment_epoch | String | 1..1 | |
| native_generation | String | 1..1 | |
| grant_ref | String | 1..1 | |
| conflict_key | String | 1..1 | |
| designated_adapter | String | 1..1 | |
| target_ref | String | 1..1 | |
| argument_digest | String | 1..1 | |
| policy_revision | String | 1..1 | |
| deadline_ref | String | 1..1 | |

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
    "authorization_ref",
    "reservation_ref",
    "intent_ref",
    "attempt_id",
    "case_revision",
    "assignment_epoch",
    "native_generation",
    "grant_ref",
    "conflict_key",
    "designated_adapter",
    "target_ref",
    "argument_digest",
    "policy_revision",
    "deadline_ref",
    "assignment_scope_ref"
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
      "description": "Stable original role attempt"
    },
    "authorization_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E004"
    },
    "reservation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E391"
    },
    "intent_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original protected operation"
    },
    "attempt_id": {
      "type": "string",
      "minLength": 1,
      "description": "Immutable provider attempt"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Protected case revision"
    },
    "assignment_epoch": {
      "type": "string",
      "minLength": 1,
      "description": "Original assignment epoch"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Exact authorized native session generation"
    },
    "grant_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Current M27 authority"
    },
    "conflict_key": {
      "type": "string",
      "minLength": 1,
      "description": "Original protected contention key"
    },
    "designated_adapter": {
      "type": "string",
      "minLength": 1,
      "description": "Exact authenticated provider instance and adapter"
    },
    "target_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact provider target"
    },
    "argument_digest": {
      "type": "string",
      "minLength": 1,
      "description": "Canonical immutable argument hash"
    },
    "policy_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Approved authorization policy"
    },
    "deadline_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact earliest applicable expiry"
    },
    "assignment_scope_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Protected immutable assignment ID and epoch, exact declarations for role and task kind and the exact case ID/revision of that kind."
    }
  },
  "additionalProperties": false
}
```
