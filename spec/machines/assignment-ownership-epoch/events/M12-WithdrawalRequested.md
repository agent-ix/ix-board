---
id: M12-WithdrawalRequested
title: "Assignment withdrawal requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M12-WithdrawalRequested] Assignment withdrawal requested

This Board-local input supports FR-1572. For an offered member withdrawal, the authenticated Controller publication supplies the exact M49 operation, assignment revision and member scope. M12 independently qualifies the original Case and Custody readbacks for that same operation under the Board commit fence. It reads the original E076 and, when issued, the matching successor from the owner journal. Read back every affected original effect even in a pre-active state.

The member scope binds the immutable offer revision, original E076, exact case and revision, member epoch, assignment and order. The authorized result returns just that member. A surviving member retains its state, lane, slots and custody claims. An assignment can enter Cancelled once every remaining member has a qualified disposition. An exact retry returns the same E078. The whole-order form retains its independently qualified settlement requirements.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| assignment_or_proposal | String | 1..1 | |
| expected_revision | String | 1..1 | |
| operation_ref | String | 1..1 | |
| offer_member | JsonObject | 0..1 | Required for a member-scoped offer withdrawal |

## Schema

```json
{
  "type": "object",
  "required": ["occurred_at", "assignment_or_proposal", "expected_revision", "operation_ref"],
  "properties": {
    "occurred_at": {"type": "string", "format": "date-time"},
    "assignment_or_proposal": {"type": "string", "minLength": 1},
    "expected_revision": {"type": "string", "minLength": 1},
    "operation_ref": {"type": "string", "minLength": 1},
    "offer_member": {
      "type": "object",
      "required": ["offer", "transfer", "case", "epoch", "assignment", "order"],
      "properties": {
        "offer": {"type": "object", "description": "Issuer-qualified offer and immutable revision."},
        "transfer": {"type": "object", "description": "Original issuer-qualified E076."},
        "case": {"type": "object", "description": "Exact case identity and owner revision."},
        "epoch": {"type": "integer", "minimum": 1},
        "assignment": {"type": "object", "description": "Exact issuer-qualified assignment identity."},
        "order": {"type": "integer", "minimum": 1}
      },
      "additionalProperties": false
    }
  },
  "additionalProperties": false
}
```
