---
id: E491-board-codec
title: "Board producer codec projection: assessment.actions_recorded"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/dev-team/E491
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E491-board-codec · Board decoded projection

Local Board producer/consumer codec projection of [E491](ix://agent-ix/dev-team/E491), whose sole canonical declaration is owned by dev-team. This artifact neither declares that shared kind again nor changes its producer authority. Local decoded shape for assessment.actions_recorded. Producer: Assessment owner. Consumers: M67, M68. Logical envelope subject: `assessment`; required coordinate notation: — as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| assessment | String | 1..1 |  |
| finding_dispositions | JsonObject | 0..* ordered | |

## Invariants

The local finding_dispositions sequence is an order-preserving projection of canonical finding_actions: local index i represents exactly canonical index i and the same assessed finding. Preserve every finding's original issuer-qualified identity and attribution from the immutable assessed finding set. Each finding has exactly one recorded outcome: an action with its owner, or an explicit no-action reason. Do not drop, combine, reorder or reattribute findings. An empty list is valid only when authoritative readback verifies the assessed finding set is empty; absent or incomplete finding coverage is unknown, never empty. The Assessment/FindingAction inner codecs remain owned by the M67 assessment producer; an unresolved inner field/identity codec cannot establish coverage. This event records M67 actions only: it neither publishes a downstream M66 improvement nor accepts, closes, waives or otherwise disposes an M68 obligation. Those owners require their own guarded records.

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E491; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "assessment",
    "finding_dispositions"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "assessment": {
      "type": "string",
      "minLength": 1
    },
    "finding_dispositions": {
      "type": "array",
      "items": {
        "type": "object",
        "description": "Exact indexed canonical FindingAction value under the qualified M67 owner codec; original finding identity/attribution and action-plus-owner or no-action reason are mandatory."
      }
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "assessment.actions_recorded"
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `assessment:Assessment`, `finding_actions:FindingAction[]`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Published E491 semantic delta

Read-only comparison of canonical dev-team E491 from d17b591747af216e08640e344bb2626105a05607 to b502f71fe0ca1480870149812fbf4231b72cb0d3 adds ordered finding outcomes, original attribution, verified-empty semantics and explicit M66/M68 authority separation. Those missing local rules are adopted above. The canonical SemanticId and wire version remain unchanged; this remains a Board codec projection. No upstream checkout or other catalogue change is consumed by this local correction.

Adverse-case dispositions: reversed findings, a dropped/duplicated finding, changed attribution, an action without its owner, or no-action without its reason is refused. An empty list without verified-empty source evidence remains unknown. Even a valid complete E491 supplies no M66 publication or M68 settlement authority.
