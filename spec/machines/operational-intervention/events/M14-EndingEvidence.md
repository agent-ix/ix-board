---
id: M14-EndingEvidence
title: "Intervention disposition verified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M14-EndingEvidence] Intervention disposition verified

This local candidate input supports FR-1574. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The named disposition resolves to one of resolved, withdrawn or superseded. The custody disposition resolves to exact proof of no admitted claim, durable settlement of the original ordinal, or durable M31 acceptance of reconciliation custody with the original obligation, claim, epoch, ordinal, operation lookup, budget revision and named custodian.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| obligation_ref | String | 1..1 | |
| disposition_ref | String | 1..1 | |
| evidence_set_ref | String | 1..1 | |
| custody_disposition_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","obligation_ref","disposition_ref","evidence_set_ref","custody_disposition_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"obligation_ref":{"type":"string","minLength":1},"disposition_ref":{"type":"string","minLength":1},"evidence_set_ref":{"type":"string","minLength":1},"custody_disposition_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
