---
id: M13-StepRequested
title: "Discovery step requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M13-StepRequested] Discovery step requested

This local candidate input supports FR-1573. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Every reference denotes an attributable immutable discovery record.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| campaign_ref | String | 1..1 | |
| prior_step_ref | String | 1..1 | |
| proposed_window_ref | String | 1..1 | |
| target_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","campaign_ref","prior_step_ref","proposed_window_ref","target_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"campaign_ref":{"type":"string","minLength":1},"prior_step_ref":{"type":"string","minLength":1},"proposed_window_ref":{"type":"string","minLength":1},"target_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
