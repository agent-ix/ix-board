---
id: M68-one-shot-input
title: "M68 local one-shot command and owner readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
  - type: references
    target: ix://agent-ix/ix-board/M68-one-shot-duty
---
# M68 local one-shot command and owner readback

Non-numbered M68-local input. It neither impersonates a peer event nor creates E243/E244. command selects only admission, original_key_read, owner_outcome, cancel, deadline, start or attempt_ended. The exact [M68-one-shot-duty](../M68-one-shot-duty.md) protocol defines every command's issuer, phase, original-key/terms comparison, custody and refusal. A sender cannot select historical authority for a fresh command. The controller independently resolves current command authority and original source authority.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| command | String | 1..1 | |
| command_key | String | 1..1 | minLength: 1 |
| request | JsonObject | 1..1 | |
| admission | JsonObject | 0..1 | |
| owner_record | JsonObject | 0..1 | |
| evidence | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "command",
    "command_key",
    "request",
    "evidence"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "observed_at": {
      "type": "string",
      "format": "date-time"
    },
    "command": {
      "enum": [
        "admission",
        "original_key_read",
        "owner_outcome",
        "cancel",
        "deadline",
        "start",
        "attempt_ended"
      ]
    },
    "command_key": {
      "type": "string",
      "minLength": 1
    },
    "request": {
      "type": "object"
    },
    "admission": {
      "type": "object"
    },
    "owner_record": {
      "type": "object"
    },
    "evidence": {
      "type": "object"
    }
  }
}
```

## Conditional and occurrence bindings

request resolves the complete M68-one-shot-duty view and its original issuer-qualified request. admission is required for owner_outcome, cancel, deadline, start and attempt_ended. New admission and original_key_read need no supplied admission. A supplied admission on original_key_read must independently match the found record; it cannot assert existence or absence. An exact command repeat resolves the stored original admission or recorded refusal. owner_record is required for owner_outcome, cancel, deadline, start and attempt_ended and resolves the authenticated original outcome/cancellation/clock record. evidence resolves independent command authority, exact comparisons and current native handler/custody proof. original_key_read grants only scoped read/refusal/idempotent handling. It may return the qualified pre-creation [no-admission result](../M68-one-shot-absence.md), or an M70 [scope readback](../M68-m70-scope-readback.md) at the frozen original cut without fabricating an admission. Both final paths use final_nonadmission with the same protected no-admission/no-later-application comparison; pending/unknown remains unresolved. The read grants no action, assignment or settlement and allocates no duty record.

occurred_at projects only the evidenced original producer occurrence via its qualified FR023 codec. Unknown occurrence remains unknown/unqualified for time comparisons; receipt, observed_at, delivery and replay time never substitute. observed_at retains the separate original observation. Original owner record identity and occurrence/observation are immutable. No literal Timestamp equality to an unprojected JsonObject is asserted.

## M70 original-method capture

For an actual M70 agreed-method source/purpose, request must resolve governing_scope_definition and m70_method_scope under M68-m70-method-scope. This is the M68-owned logical receiver capture, not a newly declared Quoin wire field. Authenticate the actual source/duty/task profile before deriving required presence; caller-selected generic mode, a false required flag or an alias outer event cannot bypass it. The original E281/owner record/revision/outbox, original approved method membership and frozen subject pins join the same durable method-scope reservation for admission, read and settlement. Historical receipt/readback uses original pins and current native handling; new admission still needs current independent action authority and source-plan/fence compare.
