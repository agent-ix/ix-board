---
id: E261
title: "measurement.published"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E261. measurement.published

Individual catalogue target for measurement.published. Producer: Publisher. Consumers: M64, M65, M66. Logical envelope subject: `measurement_series`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| publication_attempt | String | 1..1 |  |
| publication_receipt | String | 1..1 |  |
| collected_at | Timestamp | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| target | String | 1..1 |  |
| sealed_revision | Integer | 1..1 | min: 0 |
| sealed_cut | Timestamp | 1..1 |  |
| sample_set_reference | String | 1..1 |  |
| expires_at | Timestamp | 1..1 |  |
| current | Boolean | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E261; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "series",
    "period",
    "publication_attempt",
    "publication_receipt",
    "collected_at",
    "coverage",
    "target",
    "sealed_revision",
    "sealed_cut",
    "sample_set_reference",
    "expires_at",
    "current"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "series": {
      "type": "string",
      "minLength": 1
    },
    "period": {
      "type": "string",
      "minLength": 1
    },
    "publication_attempt": {
      "type": "string",
      "minLength": 1
    },
    "publication_receipt": {
      "type": "string",
      "minLength": 1
    },
    "collected_at": {
      "type": "string",
      "format": "date-time"
    },
    "coverage": {
      "type": "object"
    },
    "target": {
      "type": "string",
      "minLength": 1
    },
    "sealed_revision": {
      "type": "integer",
      "minimum": 0
    },
    "sealed_cut": {
      "type": "string",
      "format": "date-time"
    },
    "sample_set_reference": {
      "type": "string",
      "minLength": 1
    },
    "expires_at": {
      "type": "string",
      "format": "date-time"
    },
    "current": {
      "type": "boolean"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "measurement.published"
}
```

## Qualification

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `series:SeriesRef`, `period:TimeWindow`, `publication_evidence:EvidenceRef[]`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
