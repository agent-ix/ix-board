---
id: M14-ClaimDeadlineElapsed
title: "Intervention claim deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-ClaimDeadlineElapsed] Intervention claim deadline elapsed

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The clock cannot prove nonapplication or release an uncertain claim.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| claim_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |
| clock_authority_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","claim_ref","deadline_ref","clock_authority_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"claim_ref":{"type":"string","minLength":1},"deadline_ref":{"type":"string","minLength":1},"clock_authority_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
