---
id: M08-DeadlineElapsed
title: "Observation deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M08-DeadlineElapsed] Observation deadline elapsed

The proposed observation-supervisor fact binds the authoritative clock instance, configured deadline and exact run. The stage identifies the start or collection cutoff. The original run and current cutoff must match, and a competing accepted start or seal is resolved before applying T04 or T12.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| run | String | 1..1 | |
| deadline | String | 1..1 | |
| clock_instance | String | 1..1 | |
| stage | String | 1..1 | |
| observed_at | Timestamp | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","run","deadline","clock_instance","stage","observed_at"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"run":{"type":"string","minLength":1},"deadline":{"type":"string","minLength":1},"clock_instance":{"type":"string","minLength":1},"stage":{"type":"string","enum":["Opened","Observing"]},"observed_at":{"type":"string","format":"date-time"}},"additionalProperties":false}
```
