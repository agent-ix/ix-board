---
id: E231
title: "quota.evidence_observed"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E231. quota.evidence_observed

Individual catalogue target for quota.evidence_observed. Producer: Provider adapter. Consumers: M52, M53. Logical envelope subject: `quota_pool`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| quota_pool | String | 1..1 |  |
| dimension | String | 1..1 |  |
| capacity | Integer | 1..1 | min: 0 |
| remaining | Integer | 1..1 | min: 0 |
| reset_at | Timestamp | 0..1 |  |
| reset_generation | String | 1..1 |  |
| response_at | Timestamp | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E231; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "quota_pool",
    "dimension",
    "capacity",
    "remaining",
    "reset_generation",
    "response_at"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "quota_pool": {
      "type": "string",
      "minLength": 1
    },
    "dimension": {
      "type": "string",
      "minLength": 1
    },
    "capacity": {
      "type": "integer",
      "minimum": 0
    },
    "remaining": {
      "type": "integer",
      "minimum": 0
    },
    "reset_at": {
      "type": "string",
      "format": "date-time"
    },
    "reset_generation": {
      "type": "string",
      "minLength": 1
    },
    "response_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "quota.evidence_observed"
}
```

## Qualification

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `pool:QuotaPool`, `dimension:QuotaDimension`, `capacity:QuotaQuantity`, `remaining:QuotaQuantity`, `reset_at:Instant?`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

E231 reset_at is conditional: present only for a verified provider reset in this quota dimension. Absent reset evidence grants no replenishment, does not arm E236 and leaves reset-dependent admission unknown. This matches the shared catalogue conditional-presence rule.
