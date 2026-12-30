---
id: M09-PauseElapsed
title: "Lane pause deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-PauseElapsed] Lane pause deadline elapsed

The proposed Board lane-control clock fact matches the exact original timed pause at the current control revision. T03E and T04E independently qualify the pending drain disposition. The elapsed pause grants no authority to cancel a drain or retirement.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| lane | String | 1..1 | |
| control_revision | String | 1..1 | |
| clock_instance | String | 1..1 | |
| deadline | String | 1..1 | |
| observed_at | Timestamp | 1..1 | |
| pause | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","clock_instance","deadline","observed_at","pause"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"clock_instance":{"type":"string","minLength":1},"deadline":{"type":"string","minLength":1},"observed_at":{"type":"string","format":"date-time"},"pause":{"type":"string","minLength":1}},"additionalProperties":false}
```
