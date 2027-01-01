---
id: M66-internal
title: "M66 internal controller input"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# M66 internal controller input

Typed local completion/control input; never a new numbered shared catalogue event or provider receipt. completion_row selects exactly one documented local decision row. Original external fact references, authority, cut and discriminator remain required for forwarded/duplicate/wildcard inputs; unknown shared kind/schema is refused by the versioned decoder. It cannot convert missing public evidence into a true guard. evidence must resolve the phase-qualified EVIDENCE-AUTHORITY binding for the selected capability/issuer slot, preserving the actual M12 Assignment/AssignmentCaseBinding when assigned or positive owning no-assignment proof when autonomous. Workflow role/task-kind definitions are open data; no caller label, phase flag or self-asserted grant can qualify them. Current native handling permission is independent from original issuer/decision authority: recorded facts survive workflow revocation without granting new effects, and a fresh request cannot reuse an old identity as historical permission.

## Properties

The optional occurred_at Timestamp projects only the original producer occurrence through the exact qualified clock/type codec required by [FR-023](ix://agent-ix/spec-objects-business/FR-023). When that occurrence is known and representable, the projection is required and preserves its instant; it never uses receipt, observed_at, replay or delivery time. observed_at separately preserves the original envelope observation Timestamp. The original clock-qualified JsonObject envelope remains unchanged; no literal equality between that object and a Timestamp is asserted. A catalogue-declared unknown occurrence omits the scalar projection only through a qualified codec that preserves the original declared unknown representation. An unsupported unknown, undeclared unknown, unresolved source projection or divergent value is held/unqualified for dependent interpretation; reception time never fills the gap. See [the common projection rule](../EVIDENCE-EVENTS.md#original-occurrence-projection).

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| completion_row | String | 1..1 | |
| original_event | JsonObject | 0..1 | |
| evidence | JsonObject | 1..1 | |

## Invariants

For judgement requests, completion_row M66-T17-issue-judgement-request selects only M66_T17_issue_judgement_applied or M66_T17_issue_judgement_measuring under an independently qualified current native request capability. original_event/evidence resolve the existing unissued intent, original E488/application/window/purpose and complete actual M68 terms/policy/authority at the expected revision. Once issued or possibly sent, it cannot select fresh issuance. completion_row M66-T19-original-judgement-read selects the existing T19 same-state recorded-fact continuation for the current phase, with the processed original E488/intent and current native read authority; it only reads the original M68 key and cannot freeze terms, create a duty or resend. Missing/unknown original index is pending, never absence. These local discriminators add no public event or peer codec; see [M66-judgement-request](../M66-judgement-request.md).

Original occurrence, original observed_at and issuer-qualified event identity are immutable through retry, delivery and replay. Missing/unknown occurrence cannot establish duration and cannot be replaced by observation or reception time. The 0..1 occurrence field is a conditional normalized projection, not permission to omit a known supported occurrence or to invent an unknown wire encoding. A forwarded original_event retains its own occurrence, observation and identity. A genuinely derived controller input has its own evidenced original occurrence and causal link; construction or reception time is never used to fill unknown time on the forwarded fact.

## Schema

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "completion_row",
    "evidence"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "completion_row": {
      "type": "string"
    },
    "original_event": {
      "type": "object"
    },
    "evidence": {
      "type": "object"
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    }
  }
}
```
