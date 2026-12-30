---
id: E269
title: "improvement.measured"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E269. improvement.measured

Individual catalogue target for improvement.measured. Producer: Board analysis. Consumers: M66, M67. Logical envelope subject: `improvement`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| intervention | String | 1..1 |  |
| before_evidence | String | 1..1 |  |
| after_evidence | String | 1..1 |  |
| sample_coverage | JsonObject | 1..1 |  |
| measurement_round | String | 1..1 |  |
| baseline_interval | JsonObject | 1..1 |  |
| after_interval | JsonObject | 1..1 |  |
| sample_keys | String | 0..* |  |
| applied_at | Timestamp | 1..1 |  |
| policy_revision | String | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E269; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "intervention",
    "before_evidence",
    "after_evidence",
    "sample_coverage",
    "measurement_round",
    "baseline_interval",
    "after_interval",
    "sample_keys",
    "applied_at",
    "policy_revision"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "intervention": {
      "type": "string",
      "minLength": 1
    },
    "before_evidence": {
      "type": "string",
      "minLength": 1
    },
    "after_evidence": {
      "type": "string",
      "minLength": 1
    },
    "sample_coverage": {
      "type": "object"
    },
    "measurement_round": {
      "type": "string",
      "minLength": 1
    },
    "baseline_interval": {
      "type": "object"
    },
    "after_interval": {
      "type": "object"
    },
    "sample_keys": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      }
    },
    "applied_at": {
      "type": "string",
      "format": "date-time"
    },
    "policy_revision": {
      "type": "string",
      "minLength": 1
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "improvement.measured"
}
```

## Qualification

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `before_evidence:EvidenceRef[]`, `after_evidence:EvidenceRef[]`, `sample_coverage:Coverage`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
