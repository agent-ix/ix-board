---
id: M46-FindingClockProjectionReadback
title: "M46 exact clock projection readback"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M46-FindingClockProjectionReadback] M46 exact clock projection readback

The local M46 readback adapter attributes one possible action for one exact clock instance to the original timer owner, original issuer and clock domain. Its authenticated core commit and owner readback bind the exact subject, case/finding or attempt as applicable, policy revision, instance and action. The record itself grants no clock write, dispatch or authority to settle original business custody. Closed selector combinations ensure distinct arms and settlements. No readback is fabricated when the source reports zero eligible instances. Independently check the durable current owner record before projection. The original owner approves only its own exact scope and a replay cannot issue a second timer action.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| clock_kind | String | 1..1 | |
| action | String | 1..1 | |
| source_commit_kind | String | 1..1 | |
| clock_owner | String | 1..1 | |
| clock_issuer | String | 1..1 | |
| clock_domain | String | 1..1 | |
| clock_instance | String | 1..1 | |
| scope_revision | String | 1..1 | |
| source_commit | JsonObject | 1..1 | |
| owner_readback | JsonObject | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "clock_kind",
    "action",
    "source_commit_kind",
    "clock_owner",
    "clock_issuer",
    "clock_domain",
    "clock_instance",
    "scope_revision",
    "source_commit",
    "owner_readback"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "clock_kind": {
      "type": "string",
      "enum": [
        "unanswered",
        "verification"
      ]
    },
    "action": {
      "type": "string",
      "enum": [
        "arm",
        "settle"
      ]
    },
    "source_commit_kind": {
      "type": "string",
      "enum": [
        "finding_opened",
        "verification_committed",
        "finding_terminal"
      ]
    },
    "clock_owner": {
      "type": "string",
      "enum": [
        "M14"
      ]
    },
    "clock_issuer": {
      "type": "string",
      "minLength": 1
    },
    "clock_domain": {
      "type": "string",
      "minLength": 1
    },
    "clock_instance": {
      "type": "string",
      "minLength": 1
    },
    "scope_revision": {
      "type": "string",
      "minLength": 1
    },
    "source_commit": {
      "type": "object",
      "minProperties": 1
    },
    "owner_readback": {
      "type": "object",
      "minProperties": 1
    }
  },
  "oneOf": [
    {
      "properties": {
        "clock_kind": {
          "const": "unanswered"
        },
        "action": {
          "const": "arm"
        },
        "source_commit_kind": {
          "const": "finding_opened"
        },
        "clock_owner": {
          "const": "M14"
        }
      }
    },
    {
      "properties": {
        "clock_kind": {
          "const": "verification"
        },
        "action": {
          "const": "arm"
        },
        "source_commit_kind": {
          "const": "verification_committed"
        },
        "clock_owner": {
          "const": "M14"
        }
      }
    },
    {
      "properties": {
        "clock_kind": {
          "const": "unanswered"
        },
        "action": {
          "const": "settle"
        },
        "source_commit_kind": {
          "const": "finding_terminal"
        },
        "clock_owner": {
          "const": "M14"
        }
      }
    },
    {
      "properties": {
        "clock_kind": {
          "const": "verification"
        },
        "action": {
          "const": "settle"
        },
        "source_commit_kind": {
          "const": "finding_terminal"
        },
        "clock_owner": {
          "const": "M14"
        }
      }
    }
  ],
  "additionalProperties": false
}
```
