---
id: M08-CollectorEnded
title: "Observation collector ended"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M08-CollectorEnded] Observation collector ended

The proposed observation-supervisor fact binds the exact run, lost collector generation and provider receipt. T13 requires a verified loss and absence of a durable usable cut. An earlier durable seal is evaluated by its original identity.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| run | String | 1..1 | |
| collector_generation | String | 1..1 | |
| provider_receipt | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","run","collector_generation","provider_receipt"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"run":{"type":"string","minLength":1},"collector_generation":{"type":"string","minLength":1},"provider_receipt":{"type":"string","minLength":1}},"additionalProperties":false}
```
