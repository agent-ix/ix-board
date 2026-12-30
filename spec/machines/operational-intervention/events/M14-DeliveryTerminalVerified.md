---
id: M14-DeliveryTerminalVerified
title: "Original intervention delivery disposition verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-DeliveryTerminalVerified] Original intervention delivery disposition verified

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Original message and exact issuer are required.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| claim_ref | String | 1..1 | |
| message_ref | String | 1..1 | |
| relay_terminal_receipt_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","claim_ref","message_ref","relay_terminal_receipt_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"claim_ref":{"type":"string","minLength":1},"message_ref":{"type":"string","minLength":1},"relay_terminal_receipt_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
