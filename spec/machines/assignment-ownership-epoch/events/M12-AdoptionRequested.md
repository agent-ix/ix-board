---
id: M12-AdoptionRequested
title: "Assignment adoption requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-AdoptionRequested] Assignment adoption requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Consumption and acceptance must be independently verified by the named providers.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| recipient_generation | String | 1..1 | |
| message_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_ref","case_revision","recipient_generation","message_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_ref":{"type":"string","minLength":1},"case_revision":{"type":"string","minLength":1},"recipient_generation":{"type":"string","minLength":1},"message_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
