---
id: M43-EvidenceReadback
title: "M43 exact evidence readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M43-EvidenceReadback] M43 exact evidence readback

The Board reader records qualified original evidence for the exact Batch and membership revision. It compares the authenticated owners and each exact original receipt before using the record, with common operating contract FR-020. The timestamp is when this scoped readback was recorded. A provider occurrence retains its original time and identity in the cited record. This record cannot dispatch an effect, settle a provider operation, or announce a numbered factory event.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| subject | JsonObject | 1..1 | |
| subject_revision | JsonObject | 1..1 | |
| disposition | String | 1..1 | |
| original_records | JsonObject | 1..* ordered | |
| authority_evidence | JsonObject | 1..* ordered | |

## Qualified dispositions

| Disposition | Owning facts | Required original evidence |
|---|---|---|
| `MergeAdmission` | M47 | Original authorization readback for the exact current member head and intent. T20 admits Landing only with all pinned review coverage and an exact authorized first member. |
| `MergeRefusal` | M47/M31 | Exact authenticated final nonapplication and matching retained custody, with an independently observed matching current head (T24). |
| `LandingGroupQualification` | M44 | Original qualified group formation covering these exact member heads and order (T20). |
| `ReleaseResume` | M04/M14 and delegated sources | Original pending hold release, saved state and pinned heads. A known test live/pass/failure/no-verdict selects its exact D-002 partition. For a changed head read the exact member and old/new pins (T43–T47). |
| `HeldTestResult` | M36 | Original retained E165 for the exact request and frozen input pins. The owning failure or no-verdict is applied after Testing resumes (T12/T13). |
| `LandingQuiescence` | M47 | Resolution of the original in-flight custody and the same still-durable hold, with no conflicting current merge (T30). |

Read every reference against its declared owner and revision. Bind the original records to the current protected subject and all applicable members, intents and receipt identities. A verified discriminator makes incompatible alternatives false. Missing or inconsistent proof preserves the pending decision, and any definitive refusal retains its original validated reasons. A replay reads the original scoped outcome, without making a provider call.

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "subject",
    "subject_revision",
    "disposition",
    "original_records",
    "authority_evidence"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "subject": {
      "type": "object",
      "minProperties": 1
    },
    "subject_revision": {
      "type": "object",
      "minProperties": 1
    },
    "disposition": {
      "enum": [
        "MergeAdmission",
        "MergeRefusal",
        "LandingGroupQualification",
        "ReleaseResume",
        "HeldTestResult",
        "LandingQuiescence"
      ]
    },
    "original_records": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "minProperties": 1
      }
    },
    "authority_evidence": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "minProperties": 1
      }
    }
  },
  "additionalProperties": false
}
```
