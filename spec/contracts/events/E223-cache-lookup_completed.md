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

Board-owned event declaration for cache.lookup_completed. Producer: Cache. Consumers: M50, M51, M65. Logical envelope subject: `cache_key`; required coordinate notation: V as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The local occurred_at Timestamp records the attributable receipt, corresponding to the envelope's observed_at only after an exact qualified decoder verifies that binding. The original envelope occurred_at is a separate clock-qualified JsonObject, including explicit unknown occurrence, and is preserved unchanged. This producer projection does not equate the two wire types or authorize coercion; unresolved timestamp/inner-value mapping blocks dependent interpretation.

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

This Board declaration or distinctly identified codec projection uses the published spec-objects-business0.12.0 envelope vocabulary. Its local receipt Timestamp is not the original clock-qualified envelope occurred_at JsonObject. Preserve the complete original envelope and qualify the explicit local receipt/observed_at mapping before dependent interpretation. Canonical ownership and schema version follow merged FR-1546; type validation alone proves neither codec compatibility nor source authority. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `key:CacheKey`, `coverage:Coverage`, `freshness:Freshness`, `generation:ProviderGeneration`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Lookup variants

occurred_at is the lookup receipt time. absent contains only cache_key/lookup_outcome and envelope occurrence, and forbids invented observation time, coverage, freshness or generation. fresh/expired/dirty require all four observation metadata fields from the actual row. invalid requires invalid_reason; optional metadata may be retained only when independently known and is never authoritative. No absence branch manufactures an empty successful observation.
