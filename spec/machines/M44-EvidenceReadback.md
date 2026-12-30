---
id: M44-EvidenceReadback
title: "M44 exact evidence readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M44-EvidenceReadback] M44 exact evidence readback

The Board reader records qualified original evidence for the exact LandingGroup and group revision. It compares the authenticated owners and each exact original receipt before using the record, with common operating contract FR-020. The timestamp is when this scoped readback was recorded. A provider occurrence retains its original time and identity in the cited record. This record cannot dispatch an effect, settle a provider operation, or announce a numbered factory event.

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
| `MergeCustodyUnresolved` | M31/M47 | Original E008 or still unresolved E009 tied to the same retained merge intent. Preserve the in-flight slot (T21). |
| `PendingDissolutionQualified` | Board landing controller and M47 | Independently authorized pending dissolution request and exact original unresolved in-flight operation (T12). |
| `MergeApplied` | M31/M47 | Original qualified E009 and authoritative exact merge commit, provider receipt, and owning M47 effect disposition. Select the verified remaining partition and the previously recorded dissolution intention (T15–T17). |
| `MergeNotApplied` | M31/M47 | Original qualified E009 and authoritative exact final nonapplication disproving execution, current expected base and complete M47 effect disposition. Read the same stored intent, remaining partition and pending dissolution (T18–T20). |
| `FailedDissolutionQualified` | Board landing controller and M36/M47 | Exact original failed test and current group revision, qualified dissolution authority, complete original member partition and no in-flight custody (T10 owning write). |
| `TerminalAccountingQualified` | M43/M47 and Board landing controller | Original E429 partition with verified exact original member return or original merge receipt for every member and no unresolved custody (T24 owning write). |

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
        "MergeCustodyUnresolved",
        "PendingDissolutionQualified",
        "MergeApplied",
        "MergeNotApplied",
        "FailedDissolutionQualified",
        "TerminalAccountingQualified"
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
