---
id: M08-EvaluationRequested
title: "Sealed observation evaluation requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M08-EvaluationRequested] Sealed observation evaluation requested

The proposed Board evaluator fact binds the exact observation, run, immutable cut and evaluation time to one qualified verdict and variant-specific evidence. A qualified UNKNOWN carries a closed global gap, and the other four guards are verified false. A missing, stale or unqualified discriminator authorizes no E059.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| run | String | 1..1 | |
| observation | String | 1..1 | |
| cut | String | 1..1 | |
| evaluation_at | Timestamp | 1..1 | |
| discriminator | String | 1..1 | |
| variant_evidence | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","run","observation","cut","evaluation_at","discriminator","variant_evidence"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"run":{"type":"string","minLength":1},"observation":{"type":"string","minLength":1},"cut":{"type":"string","minLength":1},"evaluation_at":{"type":"string","format":"date-time"},"discriminator":{"type":"string","enum":["UNKNOWN","ACTION_REQUIRED","WAITING","NO_READY_WORK","CLEAR"]},"variant_evidence":{"type":"string","minLength":1}},"additionalProperties":false}
```
