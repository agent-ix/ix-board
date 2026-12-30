---
id: E243-board-codec
title: "Board producer codec projection: schedule.declared"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/dev-team/E243
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E243-board-codec · Board decoded projection

Local Board producer/consumer codec projection of [E243](ix://agent-ix/dev-team/E243), whose sole canonical declaration is owned by dev-team. This artifact neither declares that shared kind again nor changes its producer authority. Local decoded shape for schedule.declared. Producer: Service or program owner. Consumers: M57, M58, M64, M67, M68. Logical envelope subject: `scheduled_job`; required coordinate notation: — as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| owner_authority_binding | JsonObject | 1..1 | |
| job | String | 1..1 |  |
| owner_role | String | 0..1 |  |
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

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E243; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "job",
    "host_set",
    "schedule_revision",
    "clock_times",
    "deadline_seconds",
    "execution_bound_seconds",
    "claim_start_bound_seconds",
    "receipt_kind",
    "retries",
    "backfill",
    "owner_authority_binding"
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
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    },
    "owner_authority_binding": {
      "type": "object",
      "description": "Qualified EVIDENCE-AUTHORITY reference resolving the original Principal and exact declared owner/grant; no nested wire format is invented."
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "schedule.declared"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `job:ScheduledJob`, `owner:Principal`, `schedule:ScheduleRef`, `limits:PolicyRef`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Declared binding projection

owner_role is an optional display alias. owner_authority_binding resolves the actual original Principal and current or original-cut phase basis under EVIDENCE-AUTHORITY. A native service owner uses its real declaration and positive no-assignment proof; a workflow owner uses its exact independent role definition/revision and scoped grant. These are local decoder outputs with actual source-owner qualification, not additional canonical event fields.
