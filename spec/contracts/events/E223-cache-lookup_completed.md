---
id: E223
title: "cache.lookup_completed"
type: event
object: event
---
# E223. cache.lookup_completed

Individual catalogue target for cache.lookup_completed. Producer: Cache. Consumers: M50, M51, M65. Logical envelope subject: `cache_key`; required coordinate notation: V as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| cache_key | String | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| collected_at | Timestamp | 1..1 |  |
| freshness_seconds | Integer | 1..1 | min: 0 |
| generation | Integer | 1..1 | min: 0 |
| lookup_outcome | String | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E223; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "cache.lookup_completed",
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "cache_key",
    "coverage",
    "collected_at",
    "freshness_seconds",
    "generation",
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
    }
  }
}
```

## Qualification

This is an individual typed event target for consumes/raises conversion when SWM-1545 is published. The installed event extractor/schema Timestamp incompatibility applies to this declaration too; no payload field is weakened to bypass it. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `key:CacheKey`, `coverage:Coverage`, `freshness:Freshness`, `generation:ProviderGeneration`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. This explicit publication dependency applies even after the installed Timestamp schema compatibility issue is fixed.
