---
id: E257-board-codec
title: "Board codec projection: forecast.issued"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/ix-board/E257
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E257-board-codec · Board decoded projection

Expanded Board decoded projection of [E257](ix://agent-ix/ix-board/E257). This is not the canonical logical payload declaration. Local representation for forecast.issued. Producer: Board forecast controller. Consumers: M63, M64, M66. Logical envelope subject: `forecast`; required coordinate notation: — as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| population_binding | JsonObject | 1..1 | |
| forecast | String | 1..1 |  |
| forecast_kind | String | 1..1 |  |
| plan_revision | Integer | 0..1 | min: 0 |
| population | String | 0..* |  |
| horizon_at | Timestamp | 1..1 |  |
| prediction | JsonObject | 1..1 |  |
| baseline | String | 1..1 |  |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E257; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "forecast",
    "forecast_kind",
    "population",
    "horizon_at",
    "prediction",
    "baseline",
    "population_binding"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "forecast": {
      "type": "string",
      "minLength": 1
    },
    "forecast_kind": {
      "type": "string",
      "minLength": 1
    },
    "plan_revision": {
      "type": "integer",
      "minimum": 0
    },
    "population": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      }
    },
    "horizon_at": {
      "type": "string",
      "format": "date-time"
    },
    "prediction": {
      "type": "object"
    },
    "baseline": {
      "type": "string",
      "minLength": 1
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    },
    "population_binding": {
      "type": "object",
      "description": "Immutable declared population/source/task-kind/case/lifecycle-evidence profile reference under its actual owner; plan revision is required only by a plan-backed profile."
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "forecast.issued"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `population:ScopeRef`, `horizon:TimeWindow`, `prediction:ForecastValue`, `baseline:EvidenceRef`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Canonical interface boundary

The canonical declaration is [E257](ix://agent-ix/ix-board/E257). A qualified decoder must bind every canonical required field, original event/envelope identity, logical type, issuer and conditional presence before this expanded local view supplies guard evidence. A local string/reference, extra field or missing value is not an alternative wire definition and cannot satisfy a canonical field by coercion. Preserve actual conditional/choice arms; unsupported local/legacy input stays unqualified. Machines consume the canonical kind.

## Declared binding projection

population_binding is required for the exact immutable source/task-kind/case/lifecycle-evidence profile and issuer scope. plan_revision is present exactly for a plan-backed profile; no plan or ticket is fabricated for a compatible non-ticket kind. M06/M43 are initial owner profiles, not exhaustive terminal authorities. These are local decoder outputs with actual source-owner qualification, not additional canonical event fields.
