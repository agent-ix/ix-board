---
id: M14-OperationReceiptVerified
title: "Original intervention operation verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-OperationReceiptVerified] Original intervention operation verified

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Readback of operation acceptance remains distinct from independent uptake.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| claim_ref | String | 1..1 | |
| operation_ref | String | 1..1 | |
| provider_receipt_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","claim_ref","operation_ref","provider_receipt_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"claim_ref":{"type":"string","minLength":1},"operation_ref":{"type":"string","minLength":1},"provider_receipt_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
