---
id: M43-CancellationAuthorized
title: "Authorized batch cancellation decision"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M43-CancellationAuthorized] Authorized batch cancellation decision

A Board-local decision input opens the original protected operation for its exact subject and revision. Current M04 planning authority or an exact scoped delegation verified under the governing repository policy qualifies this decision. The named Board controller validates the request, exact original scope and independent evidence before any owning write. The event shows the original decision time. Provider receipts keep their own occurrence times and owners.

Independent authorized M47 readback proves every original Batch member has no merge receipt and no reserved, requested or uncertain operation for this scope. Compare the exact protected batch/member revision with M47 before revoking eligibility for a later request. A late or ambiguous original result preserves the current state and is resolved by the owner before retry.

Pin the exact original batch, membership and phase, and retain actual test, review and assignment bindings and histories. The delivery controller records only prefenced cancellation and the resulting original outbox entry. M06/M12 retain participant return or cancellation and M36/M45 retain their original test/review obligations, with verified readback for each. Their decisions and provider calls remain separately authorized and use their own exact keys. Missing policy, custody or original-operation evidence holds. A foreign, already settled or stale request cannot write or republish E219.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| original_request | JsonObject | 1..1 | |
| subject | JsonObject | 1..1 | |
| subject_revision | JsonObject | 1..1 | |
| membership_revision | JsonObject | 1..1 | |
| authority_evidence | JsonObject | 1..1 | |
| member_custody_evidence | JsonObject | 1..1 | |
| reason | JsonObject | 1..1 | |

The owning readers verify the current protected bindings and authority evidence. The schema checks the normalized value shapes.

## Authority field bindings

| Field | Binding |
|---|---|
| `occurred_at` | Timestamp of exact qualified decision. |
| `original_request` | Exact original authorization request/reference and stable operation key. |
| `subject` | Exact declared subject under the Board owner. |
| `subject_revision` | Exact current protected before revision. |
| `membership_revision` | The original membership and authoritative original case scope. |
| `authority_evidence` | Original approved planner or delegated decision and authenticated current authority. |
| `member_custody_evidence` | Independent current M47 evidence covering all exact member custody and receipts. |
| `reason` | Exact authorized cancellation or dissolution reason. |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "original_request",
    "subject",
    "subject_revision",
    "membership_revision",
    "authority_evidence",
    "member_custody_evidence",
    "reason"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "original_request": {
      "type": "object",
      "title": "RequestRef",
      "minProperties": 1
    },
    "subject": {
      "type": "object",
      "title": "Batch",
      "minProperties": 1
    },
    "subject_revision": {
      "type": "object",
      "title": "BatchRevision",
      "minProperties": 1
    },
    "membership_revision": {
      "type": "object",
      "title": "RevisionRef",
      "minProperties": 1
    },
    "authority_evidence": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "member_custody_evidence": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "reason": {
      "type": "object",
      "title": "Reason",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
