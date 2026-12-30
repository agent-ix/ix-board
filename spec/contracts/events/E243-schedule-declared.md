---
id: E243
title: "schedule.declared"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E243. schedule.declared

Individual catalogue target for schedule.declared. Producer: Service or program owner. Consumers: M57, M58, M64, M67, M68. Logical envelope subject: `scheduled_job`; required coordinate notation: — as defined in the shared catalogue. Authority is the authenticated producer fulfilling that named role for the exact subject, ownership generation and approved model revision; a caller-supplied label supplies no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Proposed local payload schema version is 1; no shared wire version is claimed until the codec agreement below is approved.

## Properties

The occurred_at occurrence projects exactly the common envelope's same wire value.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| job | String | 1..1 |  |
| owner_role | String | 1..1 |  |
| host_set | String | 0..* |  |
| schedule_revision | Integer | 1..1 | min: 0 |
| interval_seconds | Integer | 0..1 | min: 0 |
| clock_times | String | 0..* |  |
| fixed_offset | String | 0..1 |  |
| deadline_seconds | Integer | 1..1 | min: 0 |
| execution_bound_seconds | Integer | 1..1 | min: 0 |
| claim_start_bound_seconds | Integer | 1..1 | min: 0 |
| receipt_kind | String | 1..1 |  |
| retries | Integer | 1..1 | min: 0 |
| backfill | Boolean | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#payload-variants) apply. The catalogue_kind discriminator is E243; another kind's payload is rejected. A provider occurrence with explicit unknown time is retained as attributable evidence under the shared envelope, without duration authority; occurred_at here identifies this local attributable receipt.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "occurred_at",
    "job",
    "owner_role",
    "host_set",
    "schedule_revision",
    "clock_times",
    "deadline_seconds",
    "execution_bound_seconds",
    "claim_start_bound_seconds",
    "receipt_kind",
    "retries",
    "backfill"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "job": {
      "type": "string",
      "minLength": 1
    },
    "owner_role": {
      "type": "string",
      "minLength": 1
    },
    "host_set": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      }
    },
    "schedule_revision": {
      "type": "integer",
      "minimum": 0
    },
    "interval_seconds": {
      "type": "integer",
      "minimum": 0
    },
    "clock_times": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      }
    },
    "fixed_offset": {
      "type": "string",
      "minLength": 1
    },
    "deadline_seconds": {
      "type": "integer",
      "minimum": 0
    },
    "execution_bound_seconds": {
      "type": "integer",
      "minimum": 0
    },
    "claim_start_bound_seconds": {
      "type": "integer",
      "minimum": 0
    },
    "receipt_kind": {
      "type": "string",
      "minLength": 1
    },
    "retries": {
      "type": "integer",
      "minimum": 0
    },
    "backfill": {
      "type": "boolean"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "schedule.declared"
}
```

## Qualification

This individual typed event target uses the published spec-objects-business0.12.0 consumes/raises/envelope vocabulary via explicit readonly module validation; its Timestamp occurrence projects the exact same common-envelope occurred_at wire value. Source authority and binding: T3 event catalogue or reserved-range machine proposal as named above. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Shared FR-1546 draft logical fields: `job:ScheduledJob`, `owner:Principal`, `schedule:ScheduleRef`, `limits:PolicyRef`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The catalogue owner must bind the logical references above to these exact versioned producer-owned records, settle renamed/expanded fields and conditional presence, and publish the matching version before either side supplies a live guard. Until then, unresolved mappings are rejected. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.
