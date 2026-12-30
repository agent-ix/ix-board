---
id: E223-board-codec
title: "Board codec projection: cache.lookup_completed"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/ix-board/E223
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E223-board-codec · Board decoded projection

Expanded Board decoded projection of [E223](ix://agent-ix/ix-board/E223). This is not the canonical logical payload declaration. Local representation for cache.lookup_completed. Producer: Cache. Consumers: M50, M51, M65. Logical envelope subject: `cache_key`; required coordinate notation: V as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| cache_key | String | 1..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| freshness_seconds | Integer | 0..1 | min: 0 |
| generation | Integer | 0..1 | min: 0 |
| lookup_outcome | String | 1..1 |  |
| invalid_reason | String | 0..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E223; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "cache_key",
    "lookup_outcome"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "cache_key": {
      "type": "string",
      "minLength": 1
    },
    "coverage": {
      "type": "object"
    },
    "collected_at": {
      "type": "string",
      "format": "date-time"
    },
    "freshness_seconds": {
      "type": "integer",
      "minimum": 0
    },
    "generation": {
      "type": "integer",
      "minimum": 0
    },
    "lookup_outcome": {
      "type": "string",
      "minLength": 1
    },
    "invalid_reason": {
      "type": "string",
      "minLength": 1
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "allOf": [
    {
      "oneOf": [
        {
          "properties": {
            "lookup_outcome": {
              "const": "absent"
            }
          },
          "not": {
            "anyOf": [
              {
                "required": [
                  "coverage"
                ]
              },
              {
                "required": [
                  "collected_at"
                ]
              },
              {
                "required": [
                  "freshness_seconds"
                ]
              },
              {
                "required": [
                  "generation"
                ]
              }
            ]
          }
        },
        {
          "properties": {
            "lookup_outcome": {
              "enum": [
                "fresh",
                "expired",
                "dirty"
              ]
            }
          },
          "required": [
            "coverage",
            "collected_at",
            "freshness_seconds",
            "generation"
          ]
        },
        {
          "properties": {
            "lookup_outcome": {
              "const": "invalid"
            }
          },
          "required": [
            "invalid_reason"
          ]
        }
      ]
    }
  ],
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "cache.lookup_completed"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `key:CacheKey`, `coverage:Coverage`, `freshness:Freshness`, `generation:ProviderGeneration`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Lookup variants

occurred_at, when projected, is the lookup-completed event's original occurrence; observed_at is its separate original observation time. The cached observation's collected_at is another fact. absent contains cache_key/lookup_outcome, observed_at and the conditionally projected original occurrence, and forbids invented cached collected_at, coverage, freshness or generation. fresh/expired/dirty require all four observation metadata fields from the actual row. invalid requires invalid_reason; optional metadata may be retained only when independently known and is never authoritative. No absence branch manufactures an empty successful observation.

## Canonical interface boundary

The canonical declaration is [E223](ix://agent-ix/ix-board/E223). A qualified decoder must bind every canonical required field, original event/envelope identity, logical type, issuer and conditional presence before this expanded local view supplies guard evidence. A local string/reference, extra field or missing value is not an alternative wire definition and cannot satisfy a canonical field by coercion. Preserve actual conditional/choice arms; unsupported local/legacy input stays unqualified. Machines consume the canonical kind.
