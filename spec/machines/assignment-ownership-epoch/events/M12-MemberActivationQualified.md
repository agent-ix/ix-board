---
id: M12-MemberActivationQualified
title: "Assignment member activation qualified"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-MemberActivationQualified] Assignment member activation qualified

This local candidate input projects an activation qualification independently recorded by the qualified owner of the declared bound case after the exact current E075 adoption. The owner resolves through the Assignment binding's pinned role and task-kind declarations. The receipt must resolve to the named assignment and order revision, case and case revision, exact member epoch and current actor generation. Where a prior member exists, the receipt must include its verified settlement. The envelope binds the causal sequence and the attributed case authority.

This candidate has no numbered catalogue allocation and requires authority, schema and causal binding approval before runtime use. For the Change profile, M06 supplies the qualification. Historical E039 remains assignment evidence. E040 separately records M06's protected first-work move.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_ref | String | 1..1 | |
| order_revision | String | 1..1 | |
| adoption_receipt_ref | String | 1..1 | |
| case_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| member_epoch | String | 1..1 | |
| actor_generation | String | 1..1 | |
| activation_receipt_ref | String | 1..1 | |
| predecessor_settlement_ref | String | 0..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","assignment_ref","order_revision","adoption_receipt_ref","case_ref","case_revision","member_epoch","actor_generation","activation_receipt_ref"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"assignment_ref":{"type":"string","minLength":1},"order_revision":{"type":"string","minLength":1},"adoption_receipt_ref":{"type":"string","minLength":1},"case_ref":{"type":"string","minLength":1},"case_revision":{"type":"string","minLength":1},"member_epoch":{"type":"string","minLength":1},"actor_generation":{"type":"string","minLength":1},"activation_receipt_ref":{"type":"string","minLength":1},"predecessor_settlement_ref":{"type":"string","minLength":1}},"additionalProperties":false}
```
