---
id: M46-FindingSettled
title: "Finding disposition or carry committed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M46-FindingSettled] Finding disposition or carry committed

M46 publishes this cancellation only from an exact durable terminal finding commit or durable qualified carry/discharge of the exact original case/finding/review. Bind the original clock policy, issuer, kind, instance and proposal scope when applicable. Publish once per matching actually armed instance from the independent owner readback post-commit projection. The core terminal commit has no clock output. Raw E195/E196/E420, StillOpen, a read receipt, stale scope, or a missing carry do not cancel any clock and do not reset original age. The [M46-FindingClockProjection](ix://agent-ix/ix-board/M46-FindingClockProjection) binding publishes this only after scoped readback of the original durable core commit and a current applicable owner instance. An absent, already projected or unknown instance produces no new occurrence.

This is a Board-local typed design projection. It adds no numbered source subscription or write authority at a source owner.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| clock_kind | String | 1..1 | |
| clock_instance | String | 1..1 | |
| clock_issuer | String | 1..1 | |
| policy_revision | String | 1..1 | |
| scope_revision | String | 1..1 | |
| original_arm | JsonObject | 1..1 | |
| settlement_record | JsonObject | 1..1 | |
| finding | JsonObject | 1..1 | |
| review | JsonObject | 1..1 | |
| committed_finding_revision | String | 1..1 | |
| outcome | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "clock_kind",
    "clock_instance",
    "clock_issuer",
    "policy_revision",
    "scope_revision",
    "original_arm",
    "settlement_record",
    "finding",
    "review",
    "committed_finding_revision",
    "outcome"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "clock_kind": {
      "type": "string",
      "enum": [
        "unanswered",
        "verification"
      ]
    },
    "clock_instance": {
      "type": "string",
      "minLength": 1
    },
    "clock_issuer": {
      "type": "string",
      "minLength": 1
    },
    "policy_revision": {
      "type": "string",
      "minLength": 1
    },
    "scope_revision": {
      "type": "string",
      "minLength": 1
    },
    "original_arm": {
      "type": "object",
      "minProperties": 1
    },
    "settlement_record": {
      "type": "object",
      "minProperties": 1
    },
    "finding": {
      "type": "object",
      "minProperties": 1
    },
    "review": {
      "type": "object",
      "minProperties": 1
    },
    "committed_finding_revision": {
      "type": "string",
      "minLength": 1
    },
    "outcome": {
      "type": "string",
      "enum": [
        "fixed",
        "rejected",
        "deferred",
        "accepted_no_change",
        "carried",
        "discharged"
      ]
    }
  },
  "additionalProperties": false
}
```
