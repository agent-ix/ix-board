---
id: M12-TransferCancellationRequested
title: "Assignment transfer cancellation requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-TransferCancellationRequested] Assignment transfer cancellation requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Only an independently qualified final nonapplication receipt can justify releasing an old fence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| transfer_ref | String | 1..1 | |
| expected_revision | String | 1..1 | |
| no_successor_receipt | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","transfer_ref","expected_revision","no_successor_receipt"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"transfer_ref":{"type":"string","minLength":1},"expected_revision":{"type":"string","minLength":1},"no_successor_receipt":{"type":"string","minLength":1}},"additionalProperties":false}
```
