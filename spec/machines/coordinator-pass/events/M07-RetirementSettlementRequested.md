---
id: M07-RetirementSettlementRequested
title: "Coordinator retirement settlement requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M07-RetirementSettlementRequested] Coordinator retirement settlement requested

The proposed Board case-controller input binds the exact original retirement receipt and the full settlement evidence for T11B. It preserves every obligation identity. A previously unopened pass needs independently verified empty obligations, and M24 readback must still prove no registered resume remains.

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
| retirement_receipt | String | 1..1 | |
| obligations | String | 0..* | |
| m24_readback | String | 1..1 | |
| evidence_references | String | 0..* | |

## Schema

```json
{"type":"object","required":["occurred_at","pass","case_revision","program","program_revision","actor","attempt","retirement_receipt","obligations","m24_readback","evidence_references"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"pass":{"type":"string","minLength":1},"case_revision":{"type":"string","minLength":1},"program":{"type":"string","minLength":1},"program_revision":{"type":"string","minLength":1},"actor":{"type":"string","minLength":1},"attempt":{"type":"string","minLength":1},"retirement_receipt":{"type":"string","minLength":1},"obligations":{"type":"array","items":{"type":"string","minLength":1}},"m24_readback":{"type":"string","minLength":1},"evidence_references":{"type":"array","items":{"type":"string","minLength":1}}},"additionalProperties":false}
```
