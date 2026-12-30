---
id: E223
title: "cache.lookup_completed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E223. cache.lookup_completed

Individual catalogue target for cache.lookup_completed. Producer: Cache. Consumers: M50, M51, M65. Logical envelope subject: `cache_key`; required coordinate notation: V as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| cache_key | String | 1..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| freshness_seconds | Integer | 0..1 | min: 0 |
| generation | Integer | 0..1 | min: 0 |
| lookup_outcome | String | 1..1 |  |
| invalid_reason | String | 0..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E223; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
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

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `key:CacheKey`, `coverage:Coverage`, `freshness:Freshness`, `generation:ProviderGeneration`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Lookup variants

occurred_at is the lookup receipt time. absent contains only cache_key/lookup_outcome and envelope occurrence, and forbids invented observation time, coverage, freshness or generation. fresh/expired/dirty require all four observation metadata fields from the actual row. invalid requires invalid_reason; optional metadata may be retained only when independently known and is never authoritative. No absence branch manufactures an empty successful observation.
