---
id: M49-SettlementAbandoned
title: "Exact unsettled release abandoned"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M49-SettlementAbandoned] Exact unsettled release abandoned

An authoritative still-unreleased Board commit confirms the exact current tracker reopen and aborts the original settlement evaluation while retaining prior independent dispositions. The `clock_record_ref` accounts for the matched armed settlement clock or records that there is none or that the owning reference remains unverified. Only a verified matching armed instance retires. The original abandonment and dispositions remain recorded independently.

This is a Board-local committed result. It has no numbered catalogue allocation or public wire contract. Its occurrence projects the original common-envelope Timestamp; the owning reader compares the exact clock and authority in its referenced record.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| attempt_ref | String | 1..1 | |
| attempt_revision | String | 1..1 | |
| scope_ref | String | 1..1 | |
| clock_record_ref | String | 1..1 | |
| evidence_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "attempt_ref",
    "attempt_revision",
    "scope_ref",
    "clock_record_ref",
    "evidence_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "attempt_ref": {
      "type": "string",
      "minLength": 1
    },
    "attempt_revision": {
      "type": "string",
      "minLength": 1
    },
    "scope_ref": {
      "type": "string",
      "minLength": 1
    },
    "clock_record_ref": {
      "type": "string",
      "minLength": 1
    },
    "evidence_ref": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
