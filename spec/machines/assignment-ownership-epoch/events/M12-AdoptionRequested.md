---
id: M12-AdoptionRequested
title: "Assignment adoption requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-AdoptionRequested] Assignment adoption requested

This local candidate input supports FR-1572. It has no numbered catalogue allocation and cannot authorize a runtime transition until schema, issuer and causal binding are approved. Board resolves the immutable issued Assignment revision by the original operation lookup. The supplied uptake and turn references lead to original Runtime M29 E333. Follow its original E067 cause to the independent M26 protected ingress readback and verify the assignment, immutable issued revision, case member, original protected native invocation identity and native attempt, native turn and original occurrence. Separately verify current M27 seat and generation. Current authority or a caller reference alone cannot supply a missing original chain. Independently verify the declared delivery route matched to the immutable Board record. A `relay_routed` adoption separately requires the original Relay message and delivery attempt and applicable E101 consumption, independently read from Relay. A `native_binding` forbids those fields and uses exact original native and Board readback. The caller cannot use this discriminator to change the issued route. The original issuing route determines whether a separately verified pre-issuance E105 is part of the durable issuance basis. Neither this request nor standalone Coordinator issuance is an offer or recipient consent.

## Properties

For an offered successor, the adoption request binds one exact case member and attempted revision to its issuance. A ticket attempt names the historical E039 successor revision. A standalone attempt names the issued subject revision. M12 reads the case-owner revision independently under the commit fence. Its qualified refusal preserves both revisions.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| case_member | JsonObject | 0..1 | Required for an offered successor |
| recipient_generation | String | 1..1 | |
| delivery_route | String | 1..1 | |
| message_ref | String | 0..1 | |
| assignment_revision | String | 1..1 | |
| consumption_ref | String | 0..1 | |
| acknowledgement_ref | String | 1..1 | |
| native_turn_ref | String | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_ref","case_revision","recipient_generation","assignment_revision","acknowledgement_ref","native_turn_ref","delivery_route"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_ref":{"type":"string","minLength":1},"case_revision":{"type":"string","minLength":1},"case_member":{"type":"object"},"recipient_generation":{"type":"string","minLength":1},"message_ref":{"type":"string","minLength":1},"assignment_revision":{"type":"string","minLength":1},"consumption_ref":{"type":"string","minLength":1},"acknowledgement_ref":{"type":"string","minLength":1},"native_turn_ref":{"type":"string","minLength":1},"delivery_route":{"type":"string","enum":["native_binding","relay_routed"]}},"additionalProperties":false,"oneOf":[{"properties":{"delivery_route":{"const":"relay_routed"}},"required":["message_ref","consumption_ref"]},{"properties":{"delivery_route":{"const":"native_binding"}},"not":{"anyOf":[{"required":["message_ref"]},{"required":["consumption_ref"]}]}}]}
```
