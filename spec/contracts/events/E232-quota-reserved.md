---
id: E232
title: "quota.reserved"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E232. quota.reserved

Canonical Board-owned logical declaration from FR-1546 at b502f71fe0ca1480870149812fbf4231b72cb0d3. SemanticId: ix://agent-ix/ix-board/E232. Producer: Quota gate. Emitting authority/machine: M52/M53. Logical subject: `quota_pool`. Required envelope context: —. Catalogue consumers: M52, M53; examined row consumers: M50, M52, M53. Wire schema version is the string `1`. Authenticate the producer in exact subject/scope/generation; a role label grants no authority. Identity aliases retain the sole issuing authority in FR-020. Other nested values retain the owning record/provider authority named by the FR-1546 type binding; the event producer verifies that authority and cannot invent or reissue the referenced record.

## Properties

occurred_at conditionally projects only the original envelope occurrence through the qualified clock/type codec. A known supported occurrence requires its exact original instant. An actually declared unknown may omit the scalar only through a codec preserving the original unknown representation; unsupported/undeclared unknown or unresolved known projection is held/unqualified. observed_at separately preserves original envelope observation. Reception/replay time replaces neither field. No literal JsonObject/Timestamp equality or new clock profile is asserted. Other required coordinates are composed from the common envelope.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| pool | JsonObject | 1..1 |  |
| dimension | JsonObject | 1..1 |  |
| request | JsonObject | 1..1 |  |
| cost | JsonObject | 1..1 |  |

## Logical type and owner bindings

| Field | Exact catalogue logical type | Presence and authority |
|---|---|---|
| pool | `QuotaPool` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| dimension | `QuotaDimension` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| request | `SourceRun` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| cost | `QuotaQuantity` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |

## Invariants

All logical fields without ? are required, including collection properties whose empty value needs verified empty coverage. Collection multiplicity 0..* never makes the JSON property optional. Subject, references and required coordinates must agree by full issuer-qualified identity and applicable revision. Missing required fields, unresolved inner codec, wrong issuer/version, conflicting identity or failed coordinate binding refuses dependent interpretation. Replay preserves original event identity, original occurrence and observation. This event grants no other machine effect authority.

## Schema

Canonical logical outer shape. JsonObject markers preserve the exact logical types above; no inner owner codec is invented. The reader additionally enforces conditional presence and the immutable original-occurrence projection rule.

```json
{
  "type": "object",
  "required": [
    "observed_at",
    "pool",
    "dimension",
    "request",
    "cost"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    },
    "pool": {
      "type": "object",
      "description": "QuotaPool logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "dimension": {
      "type": "object",
      "description": "QuotaDimension logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "request": {
      "type": "object",
      "description": "SourceRun logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "cost": {
      "type": "object",
      "description": "QuotaQuantity logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    }
  },
  "additionalProperties": false
}
```

## Local decoded view

[E232-board-codec](E232-board-codec.md) retains the prior expanded representation as a distinctly named local projection. Machine consumes/raises and operating event bindings target canonical E232. A qualified decoder joins the local evidence view to this exact canonical declaration. No expanded field supplies a second canonical shape. Unsupported local/legacy arms stay unqualified. No implementation, fixture, service or inner-codec conformance is claimed.
