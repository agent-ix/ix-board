---
id: M69-CheckWaiverReadback
title: "Committed feature-check waiver readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M69-CheckWaiverReadback] Committed feature-check waiver readback

Read the original authorized E276 and M68's authoritative Waived disposition for the same current request, delivered revision and checker duty revision. A missing, refused or unrelated M68 disposition provides no waiver readback. Original E276 can arrive first. The later verified commit remains observable with or without an armed timer.

This machine-local readback can qualify feature closure once. Clock retirement requires the separate exact M69-CheckDutySettled readback and its matched prior timer.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| request_ref | String | 1..1 | |
| request_revision | String | 1..1 | |
| delivered_revision | String | 1..1 | |
| duty_ref | String | 1..1 | |
| duty_revision | String | 1..1 | |
| original_waiver_ref | String | 1..1 | |
| authority_record_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at", "request_ref", "request_revision", "delivered_revision",
    "duty_ref", "duty_revision", "original_waiver_ref", "authority_record_ref"
  ],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "request_ref": { "type": "string", "minLength": 1 },
    "request_revision": { "type": "string", "minLength": 1 },
    "delivered_revision": { "type": "string", "minLength": 1 },
    "duty_ref": { "type": "string", "minLength": 1 },
    "duty_revision": { "type": "string", "minLength": 1 },
    "original_waiver_ref": { "type": "string", "minLength": 1 },
    "authority_record_ref": { "type": "string", "minLength": 1 }
  },
  "additionalProperties": false
}
```
