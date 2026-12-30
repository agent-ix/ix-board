---
id: M14-UnusedReturnVerified
title: "Unused original intervention verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-UnusedReturnVerified] Unused original intervention verified

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The authoritative evidence excludes late application for the original intent.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| claim_ref | String | 1..1 | |
| lookup_ref | String | 1..1 | |
| final_nonapplication_receipt | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","claim_ref","lookup_ref","final_nonapplication_receipt"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"claim_ref":{"type":"string","minLength":1},"lookup_ref":{"type":"string","minLength":1},"final_nonapplication_receipt":{"type":"string","minLength":1}},"additionalProperties":false}
```
