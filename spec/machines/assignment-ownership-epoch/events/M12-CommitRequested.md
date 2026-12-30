---
id: M12-CommitRequested
title: "Assignment commit requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-CommitRequested] Assignment commit requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The durable reservation reference resolves to the exact bound cases and their original role, task-kind, case and approval pins. The original lookup retrieves the matching durable M05 preparations only for claims governed by M05. An ordered ticket set applies only when the owning policy declares that projection. The original authorization and preparation receipts carry no permanent spend or issued epoch.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| proposal_ref | String | 1..1 | |
| reservation_ref | String | 1..1 | |
| original_lookup | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","proposal_ref","reservation_ref","original_lookup"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"proposal_ref":{"type":"string","minLength":1},"reservation_ref":{"type":"string","minLength":1},"original_lookup":{"type":"string","minLength":1}},"additionalProperties":false}
```
