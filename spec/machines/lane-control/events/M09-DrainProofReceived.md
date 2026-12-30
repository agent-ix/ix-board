---
id: M09-DrainProofReceived
title: "Lane drain proof received"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-DrainProofReceived] Lane drain proof received

The proposed capacity-controller fact names the exact original drain and its capacity or retirement reason. Current coverage and custody evidence must prove no active assignment, outstanding placement custody, live tool, child, build or wait before T08 or T09.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| lane | String | 1..1 | |
| control_revision | String | 1..1 | |
| drain | String | 1..1 | |
| reason | String | 1..1 | |
| custody_evidence | String | 0..* | |
| coverage | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","drain","reason","custody_evidence","coverage"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"drain":{"type":"string","minLength":1},"reason":{"type":"string","enum":["capacity","retire"]},"custody_evidence":{"type":"array","items":{"type":"string","minLength":1}},"coverage":{"type":"string","minLength":1}},"additionalProperties":false}
```
