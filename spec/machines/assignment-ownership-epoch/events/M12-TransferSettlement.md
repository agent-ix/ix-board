---
id: M12-TransferSettlement
title: "Assignment transfer custody verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-TransferSettlement] Assignment transfer custody verified

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The evidence record binds exact members, old fences, outstanding dispositions and successor authority.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| transfer_ref | String | 1..1 | |
| custody_evidence | String | 1..1 | |
| authority_revision | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","transfer_ref","custody_evidence","authority_revision"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"transfer_ref":{"type":"string","minLength":1},"custody_evidence":{"type":"string","minLength":1},"authority_revision":{"type":"string","minLength":1}},"additionalProperties":false}
```
