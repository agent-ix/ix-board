---
id: M09-DrainRequested
title: "Lane drain requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-DrainRequested] Lane drain requested

The proposed input preserves the exact scoped actor, authority, lane, control revision and attempt. The operator can request the permitted capacity or retirement reason for T05A or a retirement while paused for T14. T05B requires the current capacity controller and its exact capacity basis.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| lane | String | 1..1 | |
| control_revision | String | 1..1 | |
| actor | String | 1..1 | |
| authority_reference | String | 1..1 | |
| attempt | String | 1..1 | |
| reason | String | 1..1 | |
| deadline | String | 1..1 | |
| capacity_basis | String | 0..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","actor","authority_reference","attempt","reason","deadline"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"authority_reference":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"reason":{"type":"string","enum":["capacity","retire"]},"deadline":{"type":"string","minLength":1},"capacity_basis":{"type":"string","minLength":1}},"additionalProperties":false}
```
