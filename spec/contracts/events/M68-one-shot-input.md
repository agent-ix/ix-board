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

request resolves the complete M68-one-shot-duty view and its original issuer-qualified request. admission is required for owner_outcome, cancel, deadline, start and attempt_ended. New admission and original_key_read need no supplied admission. A supplied admission on original_key_read must independently match the found record; it cannot assert existence or absence. An exact command repeat resolves the stored original admission or recorded refusal. owner_record is required for owner_outcome, cancel, deadline, start and attempt_ended and resolves the authenticated original outcome/cancellation/clock record. evidence resolves independent command authority, exact comparisons and current native handler/custody proof. original_key_read grants only scoped read/refusal/idempotent handling. It may return a qualified [no-admission result](../M68-one-shot-absence.md); it never allocates a record.

occurred_at projects only the evidenced original producer occurrence via its qualified FR023 codec. Unknown occurrence remains unknown/unqualified for time comparisons; receipt, observed_at, delivery and replay time never substitute. observed_at retains the separate original observation. Original owner record identity and occurrence/observation are immutable. No literal Timestamp equality to an unprojected JsonObject is asserted.
