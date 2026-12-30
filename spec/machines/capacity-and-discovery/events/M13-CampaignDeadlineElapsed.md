---
id: M13-CampaignDeadlineElapsed
title: "Capacity campaign deadline elapsed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M13-CampaignDeadlineElapsed] Capacity campaign deadline elapsed

This local candidate input supports FR-1573. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. A deadline records only the exact elapsed campaign timer. Complete steps require separate proof.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| campaign_ref | String | 1..1 | |
| deadline_ref | String | 1..1 | |
| clock_domain_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","campaign_ref","deadline_ref","clock_domain_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"campaign_ref":{"type":"string","minLength":1},"deadline_ref":{"type":"string","minLength":1},"clock_domain_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
