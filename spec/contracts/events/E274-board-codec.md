---
id: E274-board-codec
title: "Board codec projection: obligation.assigned"
type: event
object: event
relationships:
  - type: references
    target: ix://agent-ix/ix-board/E274
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# E274-board-codec · Board decoded projection

Expanded Board decoded projection of [E274](ix://agent-ix/ix-board/E274). This is not the canonical logical payload declaration. Local representation for obligation.assigned. Producer: Board schedule controller. Consumers: M07, M29, M68, M69. Logical envelope subject: `obligation`; required coordinate notation: P? as defined in the shared catalogue. Original fact authority is the authenticated issuer satisfying the exact owning capability/issuer profile for this subject, generation and model revision at its original cut. Workflow names are profile aliases, not role-definition values. Current handler permission is checked separately through EVIDENCE-AUTHORITY: a revoked old workflow grant cannot erase a retained fact or prevent native idempotent receipt/reconciliation, and native handling cannot authorize a new workflow action. A title or caller-supplied label grants no authority. Each occurrence uses [the common envelope](ix://agent-ix/dev-team/factory-event-envelope). Local decoded payload revision is 1. The canonical wire schema version is the string `1` under FR-1546; dependent moves still require an exact qualified decoder for the local expanded fields, references, envelope and inner values.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| authority_binding | JsonObject | 1..1 | |
| duty_declaration | JsonObject | 1..1 | |
| bound_principal | JsonObject | 1..1 | |
| principal_profile_ref | JsonObject | 1..1 | |
| principal_profile_revision | JsonObject | 1..1 | |
| principal_profile_kind | String | 1..1 | |
| principal_generation | JsonObject | 1..1 | |
| principal_lifecycle_evidence | JsonObject | 1..1 | |
| service_instance | JsonObject | 0..1 | |
| duty_assignment | JsonObject | 0..1 | |
| duty_case_binding | JsonObject | 0..1 | |
| duty_instance | String | 1..1 |  |
| role | String | 0..1 |  |
| due_at | Timestamp | 1..1 |  |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |

## Invariants

The event is immutable and deduplicated by its original issuer-qualified runtime event_id; this declaration is not an identity issuer. Payload fields above are specific to this kind. Missing mandatory values block dependent transitions and are not converted to zero, false, empty history or a receipt. All per-kind enum, conditional, nested-type and temporal rules in [EVIDENCE-EVENTS](../EVIDENCE-EVENTS.md#local-decoded-payload-variants) apply. The catalogue_kind discriminator is E274; another kind's payload is rejected. Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding.

## Schema

Derived human-facing payload schema; the Properties table and per-kind normative rules are authoritative. Shared-envelope and nested neighbor schemas retain their owning contract qualification requirement.

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "duty_instance",
    "due_at",
    "authority_binding",
    "duty_declaration",
    "bound_principal",
    "principal_profile_ref",
    "principal_profile_revision",
    "principal_profile_kind",
    "principal_generation",
    "principal_lifecycle_evidence"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "duty_instance": {
      "type": "string",
      "minLength": 1
    },
    "role": {
      "type": "string",
      "minLength": 1
    },
    "due_at": {
      "type": "string",
      "format": "date-time"
    },
    "bound_session": {
      "type": "string",
      "minLength": 1
    },
    "assignment_epoch": {
      "type": "integer",
      "minimum": 0
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    },
    "authority_binding": {
      "type": "object",
      "description": "Phase-qualified EVIDENCE-AUTHORITY for actual handling; original issuer remains independent."
    },
    "duty_declaration": {
      "type": "object",
      "description": "Original owner-qualified duty role/task-kind/case declaration and revision; no inner wire codec is invented."
    },
    "bound_principal": {
      "type": "object",
      "description": "Actual duty principal under the declared Role and governing owner profile."
    },
    "duty_assignment": {
      "type": "object",
      "description": "Actual M12 Assignment reference when assigned; never fabricated for an autonomous duty."
    },
    "duty_case_binding": {
      "type": "object",
      "description": "Actual M12 AssignmentCaseBinding when assigned, preserving all six pins and applicable epoch/adoption."
    },
    "principal_profile_ref": {
      "type": "object",
      "description": "Exact immutable owning principal/lifecycle profile reference from duty_declaration; not a caller mode."
    },
    "principal_profile_revision": {
      "type": "object",
      "description": "Actual owner-qualified immutable profile revision."
    },
    "principal_profile_kind": {
      "type": "string",
      "description": "Qualified local proof protocol: runtime_session or service_instance, selected by the actual owner profile.",
      "enum": [
        "runtime_session",
        "service_instance"
      ]
    },
    "principal_generation": {
      "type": "object",
      "description": "Exact lifecycle generation under its actual Runtime or service owner; no inner codec is invented."
    },
    "principal_lifecycle_evidence": {
      "type": "object",
      "description": "Authentic owning lifecycle readback for the bound principal/generation and actual instance/session."
    },
    "service_instance": {
      "type": "object",
      "description": "Actual owner-qualified service execution identity, required for a service_instance profile."
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "obligation.assigned",
  "allOf": [
    {
      "if": {
        "properties": {
          "principal_profile_kind": {
            "const": "runtime_session"
          }
        },
        "required": [
          "principal_profile_kind"
        ]
      },
      "then": {
        "required": [
          "bound_session"
        ]
      }
    },
    {
      "if": {
        "properties": {
          "principal_profile_kind": {
            "const": "service_instance"
          }
        },
        "required": [
          "principal_profile_kind"
        ]
      },
      "then": {
        "required": [
          "service_instance"
        ]
      }
    }
  ]
}
```

## Qualification

This Board declaration or distinctly identified codec projection uses the published event/envelope vocabulary and original-occurrence rule. Structural validation does not qualify the JsonObject-to-Timestamp source projection, inner codec or source authority. Preserve the complete original envelope; any unsupported occurrence projection remains unqualified rather than becoming a reception timestamp. No implementation or provider conformance is claimed.

## Shared catalogue codec agreement

Published FR-1546 canonical logical fields: `duty:Obligation`, `role:Role`, `due_at:Instant`.

The local Properties table expands operational evidence needed by this batch. It is not an assertion that these expanded field names are already the catalogue's wire encoding. The producer and consumer owners must qualify the exact versioned decoder from these canonical logical fields to the local expanded representation, including renamed/reference/nested fields and conditional presence. An absent normative inner codec is a design dependency; conformance evidence for an already defined decoder is a future implementation qualification. Only interpretations depending on an unresolved mapping are rejected; source-independent facts retain their original evidence. The common envelope carries subject identity and conditional coordinates; payload references must agree with those exact issuer-qualified values. The shared codec agreement remains separate from successful module shape validation.

## Canonical interface boundary

The canonical declaration is [E274](ix://agent-ix/ix-board/E274). A qualified decoder must bind every canonical required field, original event/envelope identity, logical type, issuer and conditional presence before this expanded local view supplies guard evidence. A local string/reference, extra field or missing value is not an alternative wire definition and cannot satisfy a canonical field by coercion. Preserve actual conditional/choice arms; unsupported local/legacy input stays unqualified. Machines consume the canonical kind.

## Declared binding projection

The local role is an optional display alias, not the canonical Role identity or grant. duty_declaration and bound_principal resolve that actual owner-qualified Role; assigned work additionally resolves duty_assignment/duty_case_binding under real M12, with all six pins and applicable epoch/adoption. bound_session is present only for an actual session-based owner profile; assignment_epoch is only an optional qualified legacy numeric projection and cannot replace the actual M12 epoch. Autonomous duty authority needs positive owning no-assignment proof. Missing optional session/epoch never fabricates one and never bypasses a profile that actually requires it. These are local decoder outputs with actual source-owner qualification, not additional canonical event fields.

## Profile-conditioned principal proof

principal_profile_ref/revision must resolve the original immutable owner profile pinned by duty_declaration, and its qualified kind must agree with the canonical Role and bound_principal. Compare the actual owner's requirements before choosing a proof path: a caller cannot downgrade a Runtime owner to service_instance to skip session/epoch/seat evidence. Runtime-session profiles require a genuine bound_session and its actual Runtime lifecycle generation; service-instance profiles require real service_instance and owner lifecycle generation with positive no-assignment proof when autonomous. principal_lifecycle_evidence authenticates that owner and exact principal/instance/generation. JSON Schema enforces the two minimum local presence arms; actual profile-required M12 epochs, native seats, custody or additional Runtime requirements still need independent owning proof, never a guessed legacy numeric projection. A non-session service profile needs no fabricated session, seat or epoch. T29 retirement uses exact ended/replaced evidence rather than requiring liveness; unsupported/mismatched identity, generation, profile or owner evidence remains unqualified. These are local decoder fields only; canonical E274 payload and original occurrence/identity are unchanged.
