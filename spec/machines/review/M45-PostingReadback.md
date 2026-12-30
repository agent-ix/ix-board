---
id: M45-PostingReadback
title: "Original review posting readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M45-PostingReadback] Original review posting readback

## Qualification

The Board review reader records factual readback from the original Board/M31 posting authority and, for a stored or finally absent record, from attributable Linear evidence. The review is the same original ID and round, full frozen subject and revision, approved reviewer generation, original authorized M31 intent, operation, stable key and attempt. The timestamps and identities of the provider facts remain attached to the cited authoritative records. The reader may query those records independently of any delivery notification. The local occurrence timestamp is when this scoped readback was recorded.

| Disposition | Exact source facts |
|---|---|
| `DispatchObserved` | Original authenticated E005 through M31/Linear and the exact still-owned intent/attempt. Current versus affirmatively stale subject selects the separate M45 branches. |
| `AttemptRecovered` | Current authenticated M31 allocation and evidence of the exact original dispatched or stored attempt from Linear or M31's independently verified provider readback. An absent delivery, current absence alone, a reservation without dispatch/effect evidence, or another attempt cannot qualify. The original E005 is not required and is not issued. |
| `FinalRefused` | Original authenticated E007 with settled M31 custody and verified final nonapplication of the same request. |
| `Uncertain` | Original authenticated E008 or equivalent attributable authoritative uncertainty for the same attempt, preserving custody. |
| `ReconciledAbsent` | Original authenticated E009 or exact independently qualified original M31/Linear outcome proving final nonapplication and settled custody. A missing record alone does not qualify. |
| `ReconciliationPending` | Original M31 and provider readback confirms the same custody is unresolved or exact results are incomplete. |
| `RecordedCurrent` | Independently observed original Linear record and exact original M31 attempt, current complete authorized review binding and complete finding inventory of this same head. This accepts positive readback even if E009 is never delivered. |
| `RecordedStale` | Same original Linear record and M31 attempt, exact complete attribution and inventory, with positive proof that the original frozen subject has since moved. The receipt is retained as history and establishes no current applicability. |

Normalize one attributable outcome on one evidence cut. A known branch disproves incompatible branches. Missing or contradictory evidence remains unqualified, with the original intent held. A superseded frozen subject on the same original review differs from a foreign or stale operation revision. A foreign intent, attempt, review round, worker generation or mismatched subject is refused and cannot consume the original. No readback can post again, name a newly allocated attempt or recreate E005, E007, E008 or E009.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| review | JsonObject | 1..1 | |
| review_round | JsonObject | 1..1 | |
| review_revision | JsonObject | 1..1 | |
| frozen_subject | JsonObject | 1..1 | |
| reviewer_generation | JsonObject | 1..1 | |
| intent | JsonObject | 1..1 | |
| operation | JsonObject | 1..1 | |
| attempt | JsonObject | 1..1 | |
| original_key | JsonObject | 1..1 | |
| disposition | String | 1..1 | |
| owner_records | JsonObject | 1..* ordered | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "review",
    "review_round",
    "review_revision",
    "frozen_subject",
    "reviewer_generation",
    "intent",
    "operation",
    "attempt",
    "original_key",
    "disposition",
    "owner_records"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "review": {
      "type": "object",
      "title": "Review",
      "minProperties": 1
    },
    "review_round": {
      "type": "object",
      "title": "ReviewRound",
      "minProperties": 1
    },
    "review_revision": {
      "type": "object",
      "title": "RevisionRef",
      "minProperties": 1
    },
    "frozen_subject": {
      "type": "object",
      "title": "SubjectRef",
      "minProperties": 1
    },
    "reviewer_generation": {
      "type": "object",
      "title": "SessionGeneration",
      "minProperties": 1
    },
    "intent": {
      "type": "object",
      "title": "EffectIntent",
      "minProperties": 1
    },
    "operation": {
      "type": "object",
      "title": "OperationRef",
      "minProperties": 1
    },
    "attempt": {
      "type": "object",
      "title": "AttemptRef",
      "minProperties": 1
    },
    "original_key": {
      "type": "object",
      "title": "IdempotencyKey",
      "minProperties": 1
    },
    "disposition": {
      "enum": [
        "DispatchObserved",
        "AttemptRecovered",
        "FinalRefused",
        "Uncertain",
        "ReconciledAbsent",
        "ReconciliationPending",
        "RecordedCurrent",
        "RecordedStale"
      ]
    },
    "owner_records": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "title": "EvidenceRef",
        "minProperties": 1
      }
    }
  },
  "additionalProperties": false
}
```
