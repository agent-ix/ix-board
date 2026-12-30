---
id: M69-CheckDueReadback
title: "Original feature check deadline readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M69-CheckDueReadback] Original feature check deadline readback

The Board feature reader verifies the original M68 duty, exact request and delivered revision and, when configured, its exact original timer and E248 overdue observation. This local projection records the named missing proof and owner. No configured original timer supplies no expiry. A replay or past request revision cannot update the current duty or determine the feature's verdict.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| request_ref | String | 1..1 |  |
| request_revision | String | 1..1 |  |
| duty_ref | String | 1..1 |  |
| clock_record_ref | String | 1..1 |  |
| original_overdue_ref | String | 1..1 |  |

## Owning binding

| Binding | Value |
|---|---|
| Source issuer | M69 reads the original Scheduler E248 occurrence and the independent exact M68 duty and timer disposition |
| Subject | `work_request` |

The occurrence expresses the shared envelope's original Timestamp. The verified owner and original causal evidence retain their identity across a replay. This input is local to the owning machine and carries no numbered subscription or external effect.

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "request_ref",
    "request_revision",
    "duty_ref",
    "clock_record_ref",
    "original_overdue_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "request_ref": {
      "type": "string",
      "minLength": 1
    },
    "request_revision": {
      "type": "string",
      "minLength": 1
    },
    "duty_ref": {
      "type": "string",
      "minLength": 1
    },
    "clock_record_ref": {
      "type": "string",
      "minLength": 1
    },
    "original_overdue_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
