---
id: M12-ReservationElapsed
title: "Assignment reservation deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-ReservationElapsed] Assignment reservation deadline elapsed

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The clock reports only the original reservation deadline, never the absence of commit.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| reservation_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","reservation_ref","deadline_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"reservation_ref":{"type":"string","minLength":1},"deadline_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
