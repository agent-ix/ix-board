---
id: M12-ReservationRequested
title: "Assignment reservation requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-ReservationRequested] Assignment reservation requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The proposal reference resolves the exact durable Assignment case binding, with the declared role, task kind, case and their pinned revisions. An ordered ticket list and its per-member requirements apply only when the owning policy uses that projection. Read required grant and reservation evidence from the respective owners for the bound cases.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| proposal_ref | String | 1..1 | |
| scope_revision | String | 1..1 | |
| reservation_attempt | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","proposal_ref","scope_revision","reservation_attempt"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"proposal_ref":{"type":"string","minLength":1},"scope_revision":{"type":"string","minLength":1},"reservation_attempt":{"type":"string","minLength":1}},"additionalProperties":false}
```
