---
id: M45-DesignChangeReadback
title: "Original governing design retirement readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M45-DesignChangeReadback] Original governing design retirement readback

## Qualification

The Board review reader verifies an original governing design retirement in M02. Its exact authority, original case and revision, and successor or withdrawal disposition are independent of the Board review authority. Original attributable E020 is one readback source. A raw notification, unrelated design or revision, permission to read, superseding planning note, or unknown original disposition grants no review action. This is an unnumbered local readback and does not add an E020 subscription. Compare the exact affected review ID, round and subject with the original M02 revision. Where correction-delta might apply, independently qualify the D-005 design-revision equality and the reviewer's rule statement. Original posting custody and all finding carry/discharge remain separate required checks.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| review | JsonObject | 1..1 | |
| review_round | JsonObject | 1..1 | |
| review_revision | JsonObject | 1..1 | |
| frozen_subject | JsonObject | 1..1 | |
| retired_design_revision | JsonObject | 1..1 | |
| retirement_kind | String | 1..1 | |
| retirement_record | JsonObject | 1..1 | |
| issuer_evidence | JsonObject | 1..1 | |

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
    "retired_design_revision",
    "retirement_kind",
    "retirement_record",
    "issuer_evidence"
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
    "retired_design_revision": {
      "type": "object",
      "title": "SpecRevision",
      "minProperties": 1
    },
    "retirement_kind": {
      "enum": [
        "Successor",
        "Withdrawal"
      ]
    },
    "retirement_record": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "issuer_evidence": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
