---
id: E261-board-codec
title: "Board producer codec projection: measurement.published"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/dev-team/E261
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E261. measurement.published

Local Board producer/consumer codec projection of [E261](ix://agent-ix/dev-team/E261), whose sole canonical declaration is owned by dev-team. This artifact neither declares that shared kind again nor changes its producer authority. Local decoded shape for measurement.published. Producer: Publisher. Consumers: M64, M65, M66. Logical envelope subject: `measurement_series`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The local occurred_at Timestamp records the attributable receipt, corresponding to the envelope's observed_at only after an exact qualified decoder verifies that binding. The original envelope occurred_at is a separate clock-qualified JsonObject, including explicit unknown occurrence, and is preserved unchanged. This producer projection does not equate the two wire types or authorize coercion; unresolved timestamp/inner-value mapping blocks dependent interpretation.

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

This Board declaration or distinctly identified codec projection uses the published spec-objects-business0.12.0 envelope vocabulary. Its local receipt Timestamp is not the original clock-qualified envelope occurred_at JsonObject. Preserve the complete original envelope and qualify the explicit local receipt/observed_at mapping before dependent interpretation. Canonical ownership and schema version follow merged FR-1546; type validation alone proves neither codec compatibility nor source authority. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `series:SeriesRef`, `period:TimeWindow`, `publication_evidence:EvidenceRef[]`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
