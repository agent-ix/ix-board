---
id: M09-ResumeRequested
title: "Lane resume requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-ResumeRequested] Lane resume requested

The proposed operator input identifies the exact pause, original drain or retirement to resume or cancel. T03 and T04 separately verify pending drain disposition. T07 and T13 require the current authorized operator and exact original drain or retirement.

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
| original_control | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","actor","authority_reference","attempt","original_control"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"authority_reference":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"original_control":{"type":"string","minLength":1}},"additionalProperties":false}
```
