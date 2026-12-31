---
id: M68-m70-scope-readback
title: "M68 original agreed-method scope readback"
type: value_object
object: value_object
relationships:
  - type: references
    target: ix://agent-ix/ix-board/M68-m70-method-scope
---
# M68 original agreed-method scope readback

M68 owns this normalized native readback. It distinguishes an actual admitted duty from a pending/unknown no-instance result and an affirmative final no-admission/no-later-application verdict. It invents no duty, admission, E274, E276, deadline or Quoin wire field.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| original_scope | JsonObject | 1..1 | |
| original_request | JsonObject | 1..1 | |
| original_request_cut | JsonObject | 1..1 | |
| native_read_authority | JsonObject | 1..1 | |
| index_coverage | JsonObject | 1..1 | |
| disposition | String | 1..1 | |
| scope_marker | JsonObject | 0..1 | |
| admitted_duty | JsonObject | 0..1 | |
| original_admission | JsonObject | 0..1 | |
| original_settlement | JsonObject | 0..1 | |
| no_admission_proof | JsonObject | 0..1 | |
| no_later_application_proof | JsonObject | 0..1 | |
| protected_retirement_compare | JsonObject | 0..1 | |
| pending_reason | JsonObject | 0..1 | |

## Exact verdicts

disposition is admitted, retired_scope, pending, final_nonadmission or unknown. Authenticate the actual native M68 read authority and bind every verdict to the same issuer-qualified original plan/agreement/method scope, canonical original request and frozen original request cut. Read current authoritative request-key AND method-scope indexes with complete source/cut coverage. Missing or expired detail, no instance, no E274, an elapsed optional deadline, lost response or a partial index is never proof of unused scope or no future application.

admitted requires the actual admitted_duty and original_admission, exact instance/revision and scope reservation. retired_scope retains the native occupied marker/original admission reference after terminal detail pruning; it proves occupied scope, not unreadable full settlement. original_settlement is returned only when that original authorized outcome/acknowledgement and custody actually qualify.

pending means no instance is currently established and preserves its exact unresolved lookup, scope and reason; unknown preserves missing/conflicting coverage. Either may coexist with a pending, raced or uncertain late application. Neither can finalize M70 retirement or release request/effect custody. The published M70 source may have no optional registration/deadline and describe untimed intent. The current M68 timed one-shot route retains that intent as pending with its missing route/deadline named; it supplies no fallback duration, new clock or final no-application verdict. A separately published qualified route is not assumed.

final_nonadmission requires BOTH no_admission_proof and no_later_application_proof, plus protected_retirement_compare and complete index_coverage at the frozen original_request_cut. The actual protected compare joins the exact current M70 plan/retirement fence and native M68 request/scope index state; it establishes no duty was admitted for that request/scope AND no pending/in-flight/uncertain operation can later apply it or an alias within that original responsibility. Atomically retain the native final unadmitted scope fence/marker and original verdict. A route unable to participate, an outstanding uncertainty or missing coverage stays pending/unknown. No separate observation or caller assertion can supply these proofs. Retain this fence through pruning so a later alias cannot resurrect the old scope.

The pre-creation [M68-one-shot-absence](M68-one-shot-absence.md) outcome and this scope disposition use the single final_nonadmission verdict required by Quoin M70EvidenceDutyHandoff. For M70, either carrier must prove this same original agreement/member scope, frozen cut, complete dual-index coverage and same-boundary fence. An absent_at_cut result remains an observation; pending/unknown remains unresolved. Neither is promoted by an independently read later fence or by translating carrier names.

An admitted duty instead needs its real independent acceptance/closure or owner-authorized waiver and settled custody; no-admission proof cannot replace those outcomes. M31 effect custody remains independently accounted for and is not discharged by a no-instance verdict. Native historical reads after parent retirement preserve original pins and require current native read permission; they do not renew a workflow grant or imply a fresh admission.

## Required logical carrier shape

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "original_scope",
    "original_request",
    "original_request_cut",
    "native_read_authority",
    "index_coverage",
    "disposition"
  ],
  "properties": {
    "original_scope": {
      "type": "object"
    },
    "original_request": {
      "type": "object"
    },
    "original_request_cut": {
      "type": "object"
    },
    "native_read_authority": {
      "type": "object"
    },
    "index_coverage": {
      "type": "object"
    },
    "disposition": {
      "enum": [
        "admitted",
        "retired_scope",
        "pending",
        "final_nonadmission",
        "unknown"
      ]
    },
    "scope_marker": {
      "type": "object"
    },
    "admitted_duty": {
      "type": "object"
    },
    "original_admission": {
      "type": "object"
    },
    "original_settlement": {
      "type": "object"
    },
    "no_admission_proof": {
      "type": "object"
    },
    "no_later_application_proof": {
      "type": "object"
    },
    "protected_retirement_compare": {
      "type": "object"
    },
    "pending_reason": {
      "type": "object"
    }
  },
  "allOf": [
    {
      "if": {
        "properties": {
          "disposition": {
            "const": "final_nonadmission"
          }
        },
        "required": [
          "disposition"
        ]
      },
      "then": {
        "required": [
          "no_admission_proof",
          "no_later_application_proof",
          "protected_retirement_compare",
          "scope_marker"
        ]
      }
    },
    {
      "if": {
        "properties": {
          "disposition": {
            "const": "admitted"
          }
        },
        "required": [
          "disposition"
        ]
      },
      "then": {
        "required": [
          "admitted_duty",
          "original_admission"
        ]
      }
    }
  ]
}
```

Schema shape alone is not authority or complete coverage. Unknown original occurrence is preserved through its qualified source codec; reception time never invents a source cut or protected winner.

## Same-boundary retirement/admission exclusion

The final unadmitted scope/request fence is compared and persisted under the SAME authoritative admission-reservation boundary and revision/CAS as both request-key and method-scope admission. Every prepared, queued, deferred or alternate-key admission rechecks that fence when committing; an older positive preflight/current-parent snapshot cannot spend around it. A retirement fence winner excludes all later applications of that original scope, including aliases, and is retained after pruning. If admission or an application-capable reservation won first, no-admission is false: return the original admitted/pending/uncertain owner record and require its owning settlement or final no-application proof. Serialize both outcomes against the same native record; an empty lookup plus current parent fence is insufficient. If an actual route cannot enforce this exclusion for its in-flight claims, no_later_application_proof remains unavailable and the verdict stays pending/unknown. This is an M68 owner requirement, not a claim that the unpublished producer adapter implements it.
