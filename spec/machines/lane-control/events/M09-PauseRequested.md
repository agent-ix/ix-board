---
id: M09-PauseRequested
title: "Lane pause requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-PauseRequested] Lane pause requested

The proposed operator input names the exact authorized operator, scoped lane, control revision and attempt. T02 and T06 require a valid explicit deadline or the indefinite case. An absent deadline denotes the indefinite case and has no timer.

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
| deadline | String | 0..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","actor","authority_reference","attempt"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"authority_reference":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"deadline":{"type":"string","minLength":1}},"additionalProperties":false}
```
