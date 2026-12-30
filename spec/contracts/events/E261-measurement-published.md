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
# E261-board-codec · Board decoded projection

Local Board producer/consumer codec projection of [E261](ix://agent-ix/dev-team/E261), whose sole canonical declaration is owned by dev-team. This artifact neither declares that shared kind again nor changes its producer authority. Local decoded shape for measurement.published. Producer: Publisher. Consumers: M64, M65, M66. Logical envelope subject: `measurement_series`; required coordinate notation: — as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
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

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E261; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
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
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "measurement.published"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `series:SeriesRef`, `period:TimeWindow`, `publication_evidence:EvidenceRef[]`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
