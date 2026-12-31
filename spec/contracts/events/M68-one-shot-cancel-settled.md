---
id: M68-one-shot-cancel-settled
title: "M68 committed one-shot cancellation and clock retirement"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
  - type: references
    target: ix://agent-ix/ix-board/M68-one-shot-disposition
---
# M68 committed one-shot cancellation and clock retirement

This non-numbered M68-local post-commit fact supplies the exact terminal retirement witness for one_shot_deadline.cancel_on. The sole producer is the existing authenticated M68 obligation controller after one successful T38 protected commit. The consumer is the actual M68 native obligation-clock owner. It is neither a cancellation request nor a new workflow, waiver, acceptance or provider authority. No E### kind or E276 is created.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| retirement_fact_id | String | 1..1 | |
| outbox_reference | JsonObject | 1..1 | |
| originating_binding | String | 1..1 | |
| request_owner | JsonObject | 1..1 | |
| request_key | String | 1..1 | |
| original_request | JsonObject | 1..1 | |
| original_admission | JsonObject | 1..1 | |
| duty_instance | JsonObject | 1..1 | |
| terminal_revision | JsonObject | 1..1 | |
| terminal_outcome | String | 1..1 | |
| clock_identity | String | 1..1 | |
| clock_owner | JsonObject | 1..1 | |
| clock_instance | JsonObject | 1..1 | |
| clock_domain | JsonObject | 1..1 | |
| clock_arming_cause | JsonObject | 1..1 | |
| original_deadline | JsonObject | 1..1 | |
| protected_winner | JsonObject | 1..1 | |
| settlement | JsonObject | 1..1 | |
| acknowledgement_id | String | 1..1 | |
| custody_disposition | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "observed_at",
    "retirement_fact_id",
    "outbox_reference",
    "originating_binding",
    "request_owner",
    "request_key",
    "original_request",
    "original_admission",
    "duty_instance",
    "terminal_revision",
    "terminal_outcome",
    "clock_identity",
    "clock_owner",
    "clock_instance",
    "clock_domain",
    "clock_arming_cause",
    "original_deadline",
    "protected_winner",
    "settlement",
    "acknowledgement_id",
    "custody_disposition"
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
    "retirement_fact_id": {
      "type": "string",
      "minLength": 1
    },
    "outbox_reference": {
      "type": "object"
    },
    "originating_binding": {
      "enum": [
        "M68_T38_one_shot_Due",
        "M68_T38_one_shot_Assigned",
        "M68_T38_one_shot_InProgress",
        "M68_T38_one_shot_Waiting",
        "M68_T38_one_shot_Overdue"
      ]
    },
    "request_owner": {
      "type": "object"
    },
    "request_key": {
      "type": "string",
      "minLength": 1
    },
    "original_request": {
      "type": "object"
    },
    "original_admission": {
      "type": "object"
    },
    "duty_instance": {
      "type": "object"
    },
    "terminal_revision": {
      "type": "object"
    },
    "terminal_outcome": {
      "const": "Waived"
    },
    "clock_identity": {
      "const": "one_shot_deadline"
    },
    "clock_owner": {
      "type": "object"
    },
    "clock_instance": {
      "type": "object"
    },
    "clock_domain": {
      "type": "object"
    },
    "clock_arming_cause": {
      "type": "object"
    },
    "original_deadline": {
      "type": "object"
    },
    "protected_winner": {
      "type": "object"
    },
    "settlement": {
      "type": "object"
    },
    "acknowledgement_id": {
      "type": "string",
      "minLength": 1
    },
    "custody_disposition": {
      "type": "object"
    }
  }
}
```

## Protected original-record qualification

Resolve settlement to the exact authentic [M68-one-shot-disposition](../M68-one-shot-disposition.md) and its committed clock_retirement_fact reference. retirement_fact_id and outbox_reference must equal that original durable reference and the event envelope's original identity; recovery/redelivery never allocates another occurrence. originating_binding is exactly the successful original T38 arm retained in the protected record, not a caller's proposed operation.

Compare request_owner/request_key/original_request and original_admission to the immutable admitted tuple, duty_instance to the actual admitted instance and terminal_revision to the exact committed Waived revision and acknowledgement_id. The original source outcome/authorization, independent cancellation grant at that cut and settled custody must match that same settlement. For the M74 profile this keeps the original E508/key, admitted duty and exact original Withdrawn disposition; withdrawal alone remains insufficient. No field in this event authenticates itself or substitutes for that protected owner readback.

clock_identity is one_shot_deadline. clock_owner, clock_instance, clock_domain, clock_arming_cause and original_deadline resolve the exact original admitted clock, policy/revision/domain and original arming admission; compare all of them to the live or retained clock ledger entry and settlement. No related duty, later generation, successor clock or caller-selected domain matches. protected_winner resolves the actual original protected cancellation/deadline/terminal ordering proof that qualified T38. Missing/unreadable owner record, wrong revision/domain/winner, forged issuer or unresolved custody leaves this fact unqualified for retirement.

## Commit, delivery and recovery

T38 atomically retains the original Waived settlement, stable acknowledgement, an irrevocable retirement fence for that exact original clock, and this one stable fact/outbox reference. The fence is the authoritative logical retirement at the terminal commit; this fact observes it and supplies its typed cancellation reference. It does not perform a second settlement or require a cross-store transaction with physical timers.

Before admitting a clock expiry, the native clock owner compares the same original instance and retirement/terminal fence. A prior winning T38 commit prevents a later expiry from changing duty state or creating a new miss. Unknown fence read cannot prove eligibility. Physical timer removal and delivery can recover idempotently from the original record. Lost delivery does not leave a winning terminal duty logically armed, reopen its deadline or authorize another event identity.

Only this committed qualified fact is the new local cancellation kind. M68-one-shot-input admission, read, start, deadline, attempt-end, rejected or uncertain cancel commands do not match it. E494 and E276 continue to retire only their exact guard-qualified terminal outcome; an unaccepted/refused E276 is not a waiver. Exact repeated retirement is inert for an already retired matching clock; preserve original deadline, occurrence, ordering, missed-history and all independent custody. A foreign/stale fact cannot retire another clock.

Fresh T38 still requires its original current cancellation grant and native custody guards. Publication/receipt/replay of this committed fact uses original issuer/grant/cut and current native outbox/clock handling authority; no renewed workflow grant or arbitrary role title is required or granted. Runtime, assignment and provider custody are never released by this clock fact.

## Original occurrence projection

occurred_at projects only the evidenced original T38 terminal/fact occurrence through the qualified FR023 codec, preserving that instant when known. observed_at retains the separate original observation. An explicitly declared supported unknown occurrence is preserved by its qualified codec; unsupported unknown or divergent projection remains unqualified. Reception, redelivery, replay and observation time never fill an unknown original occurrence or establish the protected winner. Owner-qualified JsonObject clock/record references are not asserted equal to a Timestamp, and no inner owner wire format is invented.
