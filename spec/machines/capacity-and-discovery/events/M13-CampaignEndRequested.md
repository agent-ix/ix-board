---
id: M13-CampaignEndRequested
title: "Capacity campaign end requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M13-CampaignEndRequested] Capacity campaign end requested

This local candidate input supports FR-1573. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. An end request is not an accepted capacity measurement.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| campaign_ref | String | 1..1 | |
| revision | String | 1..1 | |
| cause_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","campaign_ref","revision","cause_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"campaign_ref":{"type":"string","minLength":1},"revision":{"type":"string","minLength":1},"cause_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
