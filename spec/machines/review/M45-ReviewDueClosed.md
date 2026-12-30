---
id: M45-ReviewDueClosed
title: "Committed matching review-due closure receipt"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M45-ReviewDueClosed] Committed matching review-due closure receipt

## Qualification

Close only the matching persisted M14 ObtainReview registration for the same M45 Review ID, round, scope, full frozen subject and owning policy revision. The Board first verifies the exact original effective result or independently authorized terminal supersession/withdrawal under the machine. The readback must include the committed current review outcome and exact M14 closure of that same registration and original duty key. A completed applicable E191 can settle ObtainReview even with findings remaining under their separate duty. A raw E191, E196 or E420, stored older-head evidence, a foreign round, an unresolved effect or carry, an ineffective request, or an unmatched M14 duty cannot cancel any live clock. This owner-local record is idempotent by its exact original key. Preserve unrelated deadlines, findings-age and provider reconciliation custody.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| review | JsonObject | 1..1 | |
| review_round | JsonObject | 1..1 | |
| frozen_subject | JsonObject | 1..1 | |
| policy_revision | JsonObject | 1..1 | |
| duty_key | JsonObject | 1..1 | |
| start_receipt | JsonObject | 1..1 | |
| reason | String | 1..1 | |
| applied_review_receipt | JsonObject | 1..1 | |
| closed_duty_receipt | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "review",
    "review_round",
    "frozen_subject",
    "policy_revision",
    "duty_key",
    "start_receipt",
    "reason",
    "applied_review_receipt",
    "closed_duty_receipt"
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
    "frozen_subject": {
      "type": "object",
      "title": "SubjectRef",
      "minProperties": 1
    },
    "policy_revision": {
      "type": "object",
      "title": "PolicyRevision",
      "minProperties": 1
    },
    "duty_key": {
      "type": "object",
      "title": "ObligationRef",
      "minProperties": 1
    },
    "start_receipt": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "reason": {
      "enum": [
        "ApplicableReviewRecorded",
        "Superseded",
        "Withdrawn"
      ]
    },
    "applied_review_receipt": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "closed_duty_receipt": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
