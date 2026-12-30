---
id: M14-ClaimRequested
title: "Intervention claim requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-ClaimRequested] Intervention claim requested

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The action controller binds exact epoch, original intent, and attempt ordinal before dispatch.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| obligation_ref | String | 1..1 | |
| executor_ref | String | 1..1 | |
| expected_revision | String | 1..1 | |
| action_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","obligation_ref","executor_ref","expected_revision","action_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"obligation_ref":{"type":"string","minLength":1},"executor_ref":{"type":"string","minLength":1},"expected_revision":{"type":"string","minLength":1},"action_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
