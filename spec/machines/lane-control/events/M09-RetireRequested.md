---
id: M09-RetireRequested
title: "Lane retirement requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M09-RetireRequested] Lane retirement requested

The proposed operator input binds the exact Retiring revision and the original drain and refreshed custody proof. For T11, the proof must cover assigned or reserved work, session custody, worktrees, retained resources, queued mail, unresolved effects and pending waits.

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
| drain | String | 1..1 | |
| custody_evidence | String | 0..* | |
| coverage | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","lane","control_revision","actor","authority_reference","attempt","drain","custody_evidence","coverage"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"lane":{"type":"string","minLength":1},"control_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"authority_reference":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"drain":{"type":"string","minLength":1},"custody_evidence":{"type":"array","items":{"type":"string","minLength":1}},"coverage":{"type":"string","minLength":1}},"additionalProperties":false}
```
