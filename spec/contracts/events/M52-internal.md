---
id: M52-internal
title: "M52 internal controller input"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# M52 internal controller input

Typed local completion/control input; never a new numbered shared catalogue event or provider receipt. completion_row selects exactly one documented local decision row. Original external fact references, authority, cut and discriminator remain required for forwarded/duplicate/wildcard inputs; unknown shared kind/schema is refused by the versioned decoder. It cannot convert missing public evidence into a true guard.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| completion_row | String | 1..1 | |
| original_event | JsonObject | 0..1 | |
| evidence | JsonObject | 1..1 | |

## Schema

```json
{"type":"object","additionalProperties":false,"required":["occurred_at","completion_row","evidence"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"completion_row":{"type":"string"},"original_event":{"type":"object"},"evidence":{"type":"object"}}}
```
