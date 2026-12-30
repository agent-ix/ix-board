---
id: E242
title: "observation.publication_decided"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E242. observation.publication_decided

Board-owned event declaration for observation.publication_decided. Producer: Observation store. Consumers: M56, M65. Logical envelope subject: `observation`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The local occurred_at Timestamp records the attributable receipt, corresponding to the envelope's observed_at only after an exact qualified decoder verifies that binding. The original envelope occurred_at is a separate clock-qualified JsonObject, including explicit unknown occurrence, and is preserved unchanged. This producer projection does not equate the two wire types or authorize coercion; unresolved timestamp/inner-value mapping blocks dependent interpretation.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| observation | String | 1..1 |  |
| source_run | String | 1..1 |  |
| outcome | String | 1..1 |  |
| evidence_cut | Timestamp | 1..1 |  |
| current_pointer_revision | Integer | 1..1 | min: 0 |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E242; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "observation",
    "source_run",
    "outcome",
    "evidence_cut",
    "current_pointer_revision"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "observation": {
      "type": "string",
      "minLength": 1
    },
    "source_run": {
      "type": "string",
      "minLength": 1
    },
    "outcome": {
      "type": "string",
      "minLength": 1
    },
    "evidence_cut": {
      "type": "string",
      "format": "date-time"
    },
    "current_pointer_revision": {
      "type": "integer",
      "minimum": 0
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "observation.publication_decided"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published spec-objects-business0.12.0 envelope vocabulary. Its local receipt Timestamp is not the original clock-qualified envelope occurred_at JsonObject. Preserve the complete original envelope and qualify the explicit local receipt/observed_at mapping before dependent interpretation. Canonical ownership and schema version follow merged FR-1546; type validation alone proves neither codec compatibility nor source authority. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `run:SourceRun`, `outcome:enum(published,older_than_current)`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
