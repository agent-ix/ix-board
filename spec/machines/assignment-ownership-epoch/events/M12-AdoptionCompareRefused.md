---
id: M12-AdoptionCompareRefused
title: "M12 adoption case comparison refused"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-AdoptionCompareRefused] M12 adoption case comparison refused

Board M12 emits this local version 1 original after the native or Relay adoption guards qualify and the exact current case owner proves a different revision under the owning compare. The attempted revision is the immutable M06 successor for a ticket or the issued subject revision for a standalone case. The observed revision and owner evidence name the same case, issued assignment and epoch. Unknown or unrelated evidence, or a generic write conflict, cannot emit it. M21 records the refusal and keeps Accepted. The event carries no E075, custody change or supersession authority.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| offer | JsonObject | 1..1 | |
| issued | JsonObject | 1..1 | |
| adoption | JsonObject | 1..1 | |
| attempted | JsonObject | 1..1 | |
| observed | JsonObject | 1..1 | |
| case_owner | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": ["occurred_at", "offer", "issued", "adoption", "attempted", "observed", "case_owner"],
  "properties": {
    "occurred_at": {"type": "string", "format": "date-time"},
    "offer": {"type": "object"},
    "issued": {"type": "object"},
    "adoption": {"type": "object"},
    "attempted": {"type": "object"},
    "observed": {"type": "object"},
    "case_owner": {"type": "object"}
  },
  "additionalProperties": false
}
```
