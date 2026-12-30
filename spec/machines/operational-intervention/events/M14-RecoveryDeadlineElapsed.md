---
id: M14-RecoveryDeadlineElapsed
title: "Intervention recovery window elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-RecoveryDeadlineElapsed] Intervention recovery window elapsed

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The clock is neither a clearance fact nor a fresh observed condition.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| obligation_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |
| uptake_observation_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","obligation_ref","deadline_ref","uptake_observation_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"obligation_ref":{"type":"string","minLength":1},"deadline_ref":{"type":"string","minLength":1},"uptake_observation_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
