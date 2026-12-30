---
id: M09-DrainElapsed
title: "Lane drain deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-DrainElapsed] Lane drain deadline elapsed

The proposed Board lane-control clock fact binds the original drain and deadline for the exact lane and control revision. T10 requires authoritative expiry while completion remains unverified. It records due evidence once for the original deadline and does not release custody.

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
| drain | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","clock_instance","deadline","observed_at","drain"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"clock_instance":{"type":"string","minLength":1},"deadline":{"type":"string","minLength":1},"observed_at":{"type":"string","format":"date-time"},"drain":{"type":"string","minLength":1}},"additionalProperties":false}
```
