---
id: E222
title: "source.requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E222. source.requested

Individual catalogue target for source.requested. Producer: Board command. Consumers: M50, M53, M65. Logical envelope subject: `source_run`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| source_run | String | 1..1 |  |
| operation | String | 1..1 |  |
| operation_sequence | Integer | 1..1 | min: 0 |
| caller_class | String | 1..1 |  |
| absolute_deadline | Timestamp | 1..1 |  |
| source_budget | Integer | 1..1 | min: 0 |
| purpose | String | 1..1 |  |
| deadline_instance | JsonObject | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E222; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "source_run",
    "operation",
    "operation_sequence",
    "caller_class",
    "absolute_deadline",
    "source_budget",
    "purpose",
    "deadline_instance"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "source_run": {
      "type": "string",
      "minLength": 1
    },
    "operation": {
      "type": "string",
      "minLength": 1
    },
    "operation_sequence": {
      "type": "integer",
      "minimum": 0
    },
    "caller_class": {
      "type": "string",
      "minLength": 1
    },
    "absolute_deadline": {
      "type": "string",
      "format": "date-time"
    },
    "source_budget": {
      "type": "integer",
      "minimum": 0
    },
    "purpose": {
      "type": "string",
      "minLength": 1
    },
    "deadline_instance": {
      "type": "object"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "source.requested"
}
```

## Qualification

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `run:SourceRun`, `operation:SourceOperation`, `caller_class:CallerClass`, `budget:BudgetRef`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
