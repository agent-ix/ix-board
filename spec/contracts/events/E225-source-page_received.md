---
id: E225
title: "source.page_received"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E225. source.page_received

Canonical Board-owned logical declaration from FR-1546 at b502f71fe0ca1480870149812fbf4231b72cb0d3. SemanticId: ix://agent-ix/ix-board/E225. Producer: Provider adapter. Emitting authority/machine: M50. Logical subject: `source_page`. Required envelope context: —. Catalogue consumers: M50, M51, M53, M54; examined row consumers: M50, M51, M53, M54, M56. Wire schema version is the string `1`. Authenticate the producer in exact subject/scope/generation; a role label grants no authority. Identity aliases retain the sole issuing authority in FR-020. Other nested values retain the owning record/provider authority named by the FR-1546 type binding; the event producer verifies that authority and cannot invent or reissue the referenced record.

## Properties

occurred_at conditionally projects only the original envelope occurrence through the qualified clock/type codec. A known supported occurrence requires its exact original instant. An actually declared unknown may omit the scalar only through a codec preserving the original unknown representation; unsupported/undeclared unknown or unresolved known projection is held/unqualified. observed_at separately preserves original envelope observation. Reception/replay time replaces neither field. No literal JsonObject/Timestamp equality or new clock profile is asserted. Other required coordinates are composed from the common envelope.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| page_identity | JsonObject | 1..1 |  |
| revision | JsonObject | 1..1 |  |
| cost | JsonObject | 1..1 |  |
| continuation | JsonObject | 0..1 |  |

## Logical type and owner bindings

| Field | Exact catalogue logical type | Presence and authority |
|---|---|---|
| page_identity | `PageRef` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| revision | `Revision` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| cost | `QuotaQuantity` | Required property. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |
| continuation | `CursorValue?` | Conditional; see below. Quire JsonObject retains this exact logical marker. Its named record/provider owner must supply the versioned inner codec and issuer scope before interpretation. |

## Invariants

continuation is required for a nonfinal page and omitted only when the qualified adapter proves this page final. Collection multiplicity 0..* never makes the JSON property optional. Subject, references and required coordinates must agree by full issuer-qualified identity and applicable revision. Missing required fields, unresolved inner codec, wrong issuer/version, conflicting identity or failed coordinate binding refuses dependent interpretation. Replay preserves original event identity, original occurrence and observation. This event grants no other machine effect authority.

## Schema

Canonical logical outer shape. JsonObject markers preserve the exact logical types above; no inner owner codec is invented. The reader additionally enforces conditional presence and the immutable original-occurrence projection rule.

```json
{
  "type": "object",
  "required": [
    "observed_at",
    "page_identity",
    "revision",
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
    "page_identity": {
      "type": "object",
      "description": "PageRef logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "revision": {
      "type": "object",
      "description": "Revision logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "cost": {
      "type": "object",
      "description": "QuotaQuantity logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    },
    "continuation": {
      "type": "object",
      "description": "CursorValue logical value. Its named owner/provider authority supplies the versioned inner codec and issuer constraints; arbitrary objects are not admitted."
    }
  },
  "additionalProperties": false
}
```

## Local decoded view

[E225-board-codec](E225-board-codec.md) retains the prior expanded representation as a distinctly named local projection. Machine consumes/raises and operating event bindings target canonical E225. A qualified decoder joins the local evidence view to this exact canonical declaration. No expanded field supplies a second canonical shape. Unsupported local/legacy arms stay unqualified. No implementation, fixture, service or inner-codec conformance is claimed.
