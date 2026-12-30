---
id: M12-WithdrawalRequested
title: "Assignment withdrawal requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-WithdrawalRequested] Assignment withdrawal requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Read back every original effect even if the request names a pre-active state.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_or_proposal | String | 1..1 | |
| expected_revision | String | 1..1 | |
| operation_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_or_proposal","expected_revision","operation_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_or_proposal":{"type":"string","minLength":1},"expected_revision":{"type":"string","minLength":1},"operation_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
