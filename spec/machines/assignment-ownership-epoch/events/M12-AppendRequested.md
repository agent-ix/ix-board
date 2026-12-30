---
id: M12-AppendRequested
title: "Assignment append requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-AppendRequested] Assignment append requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. The ordered member set reference resolves to immutable proposed members with their per-ticket grant claims.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| expected_revision | String | 1..1 | |
| ordered_member_set | String | 1..1 | |
| grant_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_ref","expected_revision","ordered_member_set","grant_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_ref":{"type":"string","minLength":1},"expected_revision":{"type":"string","minLength":1},"ordered_member_set":{"type":"string","minLength":1},"grant_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
