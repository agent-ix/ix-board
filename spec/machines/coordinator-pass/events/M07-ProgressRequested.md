---
id: M07-ProgressRequested
title: "Coordinator pass progress requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M07-ProgressRequested] Coordinator pass progress requested

The proposed coordinator request binds the original attempt to the exact current pass and coordinator generation. The case controller verifies original effect receipts and recorded decisions against the affected obligation identities before recording progress for T05.

This Board-local input is a draft. Runtime use requires approval of its issuer, schema and causal binding. No numbered event is allocated.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| pass | String | 1..1 | |
| case_revision | String | 1..1 | |
| program | String | 1..1 | |
| program_revision | String | 1..1 | |
| actor | String | 1..1 | |
| attempt | String | 1..1 | |
| session_generation | String | 1..1 | |
| evidence_references | String | 0..* | |

## Schema

```json
{"type":"object","required":["occurred_at","pass","case_revision","program","program_revision","actor","attempt","session_generation","evidence_references"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"pass":{"type":"string","minLength":1},"case_revision":{"type":"string","minLength":1},"program":{"type":"string","minLength":1},"program_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"session_generation":{"type":"string","minLength":1},"evidence_references":{"type":"array","items":{"type":"string","minLength":1}}},"additionalProperties":false}
```
