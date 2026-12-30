---
id: M47-MergeSourceReadback
title: "Owner-qualified merge source observation"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# [M47-MergeSourceReadback] Owner-qualified merge source observation

M47's authorized protected ingress records an exact source readback under the original owner and issuer-qualified event identity. E001/E045 qualify only a scoped change to an unmet guard after current source or M06 readback. E048 remains M06 case-cancellation evidence. E149/E162 remain original Runtime session/generation and custody evidence. Preserve the underlying receipt and scope. For a lost/fenced generation, current M31 custody distinguishes a verified undispatched fresh reservation from a known original unsettled attempt that may have dispatched. Unknown source authority “unknown” remains outside those positive alternatives. The original kind and classification are mutually exclusive before row selection.

This is a Board-local typed design projection. It adds no numbered source subscription or write authority at a source owner.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| candidate | JsonObject | 1..1 | |
| scope_revision | String | 1..1 | |
| original_kind | String | 1..1 | |
| original_issuer | String | 1..1 | |
| original_event | JsonObject | 1..1 | |
| original_readback | JsonObject | 1..1 | |
| qualified_snapshot | JsonObject | 1..1 | |
| classification | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "candidate",
    "scope_revision",
    "original_kind",
    "original_issuer",
    "original_event",
    "original_readback",
    "qualified_snapshot",
    "classification"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "candidate": {
      "type": "object",
      "minProperties": 1
    },
    "scope_revision": {
      "type": "string",
      "minLength": 1
    },
    "original_kind": {
      "type": "string",
      "enum": [
        "E001",
        "E045",
        "E048",
        "E149",
        "E162"
      ]
    },
    "original_issuer": {
      "type": "string",
      "minLength": 1
    },
    "original_event": {
      "type": "object",
      "minProperties": 1
    },
    "original_readback": {
      "type": "object",
      "minProperties": 1
    },
    "qualified_snapshot": {
      "type": "object",
      "minProperties": 1
    },
    "classification": {
      "type": "string",
      "minLength": 1
    }
  },
  "oneOf": [
    {
      "properties": {
        "original_kind": {
          "const": "E001"
        },
        "classification": {
          "enum": [
            "qualified_guard_change"
          ]
        }
      }
    },
    {
      "properties": {
        "original_kind": {
          "const": "E045"
        },
        "classification": {
          "enum": [
            "qualified_case_trigger"
          ]
        }
      }
    },
    {
      "properties": {
        "original_kind": {
          "const": "E048"
        },
        "classification": {
          "enum": [
            "qualified_case_cancellation"
          ]
        }
      }
    },
    {
      "properties": {
        "original_kind": {
          "const": "E149"
        },
        "classification": {
          "enum": [
            "fresh_undispatched",
            "original_custody_unsettled"
          ]
        }
      }
    },
    {
      "properties": {
        "original_kind": {
          "const": "E162"
        },
        "classification": {
          "enum": [
            "fresh_undispatched",
            "original_custody_unsettled"
          ]
        }
      }
    }
  ],
  "additionalProperties": false
}
```
