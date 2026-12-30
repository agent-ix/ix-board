---
id: M44-DissolutionAuthorized
title: "Authorized voluntary landing-group dissolution"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M44-DissolutionAuthorized] Authorized voluntary landing-group dissolution

A Board-local decision input opens the original protected operation for its exact subject and revision. Current scoped planner or Board landing controller authorization under the governing repository policy qualifies this decision. The named Board controller validates the request, exact original scope and independent evidence before any owning write. The event shows the original decision time. Provider receipts keep their own occurrence times and owners.

Independent M47 readback verifies the original group revision and that no member merge is reserved, requested or unresolved. Protect this no-merge comparison against an intervening dispatch and close new admission for the dissolving group before committing. Preserve verified receipts in the exact original member order. Missing or uncertain operation evidence retains original custody. Out-of-scope or already settled requests cannot commit or republish E429.

Bind cause, exact authorized disposition, original pinned membership, original operation key, and the whole landed/returning partition. Preserve the original live combined test and any unused M47 authorization as separately owned obligations. Route cancellation and revocation through M36/M47 with their original authorized receipts. Closing admission changes only this group; it does not execute an adapter call. When a merge is in flight, retain the original operation and use the existing pending dissolution path; it cannot emit E429 until the original operation settles.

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
      "title": "LandingGroup",
      "minProperties": 1
    },
    "subject_revision": {
      "type": "object",
      "title": "LandingGroupRevision",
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
