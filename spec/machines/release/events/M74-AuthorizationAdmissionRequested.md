---
id: M74-AuthorizationAdmissionRequested
title: "Release authorization admission requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M74-AuthorizationAdmissionRequested] Release authorization admission requested

The Board M74 release controller owns this protected local input and authenticates the requester under the current declared release authority profile. It evaluates T11 and T30 against the exact immutable candidate. The request is independent of an already committed E302 and confers no authorization, provider effect or M23 permission. This local event has no numbered catalogue allocation.

Bind the issuer-qualified release `subject_id`, current immutable candidate `subject_revision`, and original request identity and cause in the FR-020 envelope at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. Check the authenticated principal and its exact candidate-scoped admission capability against the authority record. Read the current reason and the complete ordered release scope from that immutable candidate. A source-supplied classification of missing authority cannot replace Board's original authoritative readback. Only verified absence on a declared route for a genuine reason ticket can qualify a new E108 request. An unreadable or stale proof holds. Exact replay reads the recorded result. Repeating the same candidate lookup cannot refile its prior decision request. [M74 operating rules](ix://agent-ix/ix-board/FR-1628).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| release | JsonObject | 1..1 | |
| candidate_revision | JsonObject | 1..1 | |
| requester | JsonObject | 1..1 | |

## Binding

| Field | Logical type | Binding rule |
|---|---|---|
| `occurred_at` | Envelope occurrence projection | Preserve the original request time. |
| `release` | `Release` | Match the exact issuer-qualified envelope subject. |
| `candidate_revision` | `Revision` | Match the exact immutable candidate and envelope subject revision. |
| `requester` | `Principal` | Match the authenticated requester qualified by the protected admission controller. |

## Schema

```json
{
  "type": "object",
  "required": ["occurred_at", "release", "candidate_revision", "requester"],
  "properties": {
    "occurred_at": {"type":"string", "format":"date-time"},
    "release": {"type":"object", "minProperties":1, "title":"Release"},
    "candidate_revision": {"type":"object", "minProperties":1, "title":"Revision"},
    "requester": {"type":"object", "minProperties":1, "title":"Principal"}
  },
  "additionalProperties": false
}
```
