---
id: M12-DispatchTerminalObserved
title: "Original delivery disposition verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-DispatchTerminalObserved] Original delivery disposition verified

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Readback names the original Relay message if issued. The exact terminal outcome is resolved from the receipt.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| relay_terminal_receipt | String | 1..1 | |
| original_dispatch_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_ref","relay_terminal_receipt","original_dispatch_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_ref":{"type":"string","minLength":1},"relay_terminal_receipt":{"type":"string","minLength":1},"original_dispatch_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
