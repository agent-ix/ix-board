---
id: M45-ReviewDueOpened
title: "Committed review-due timer receipt"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M45-ReviewDueOpened] Committed review-due timer receipt

## Qualification

A successful Board M45 admission uses the approved current review-due policy and exact original E189 to request this original M14 ObtainReview duty. The matched M14 timer registration is durably read back before the Board records the local clock start receipt. Bind one review, round, full frozen subject, duty key, policy revision and original finite deadline. A raw E189, refused or unmatched admission, unset policy, duplicate delivery or absent registration cannot start or extend the clock. The original key returns the original receipt. M14 alone evaluates expiry and journals its E085.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| review | JsonObject | 1..1 | |
| review_round | JsonObject | 1..1 | |
| frozen_subject | JsonObject | 1..1 | |
| request_record | JsonObject | 1..1 | |
| admission_receipt | JsonObject | 1..1 | |
| duty_key | JsonObject | 1..1 | |
| policy_revision | JsonObject | 1..1 | |
| deadline | Timestamp | 1..1 | |
| registration_receipt | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "review",
    "review_round",
    "frozen_subject",
    "request_record",
    "admission_receipt",
    "duty_key",
    "policy_revision",
    "deadline",
    "registration_receipt"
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
    "request_record": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "admission_receipt": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    },
    "duty_key": {
      "type": "object",
      "title": "ObligationRef",
      "minProperties": 1
    },
    "policy_revision": {
      "type": "object",
      "title": "PolicyRevision",
      "minProperties": 1
    },
    "deadline": {
      "type": "string",
      "format": "date-time"
    },
    "registration_receipt": {
      "type": "object",
      "title": "EvidenceRef",
      "minProperties": 1
    }
  },
  "additionalProperties": false
}
```
