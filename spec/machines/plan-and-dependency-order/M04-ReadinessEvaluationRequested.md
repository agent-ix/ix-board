---
id: M04-ReadinessEvaluationRequested
title: "Plan member readiness evaluation requested"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---

# [M04-ReadinessEvaluationRequested] Plan member readiness evaluation requested

This machine-local Board input has no numbered catalogue allocation. The Board planning controller binds the exact original issuer-qualified cause and protected affected-case and governing-plan lookup. The lookup supplies the authoritative case, its immutable revision, the governing plan revision and the affected membership. For delivery reevaluation, the original cause names the pinned plan edit or authorized evidence change that can affect this exact member. Resolve the affected typed edge, its declaration and the current evaluation cut from owner readback. The request contains no asserted eligibility or untyped substitute reason. Request fields identify readback scope and supply no guard facts or publish authority. Reuse the original cause identity on duplicate or reordered delivery. Where both M04 and M06 route the same original cause for this case and case revision, resolve one original readiness decision. Raw tracker or planner input cannot impersonate this scoped invocation.

For a Quoin design retirement invocation, `original_cause` identifies Quoin's authenticated original E020, and `occurred_at` preserves that original occurrence. The remaining references identify the exact affected case, its owner-issued revision and the governing plan revision. The M04 owner verifies the original durable retirement through Quoin M02 and reads the case's current design prerequisite and applicable successor coverage independently. This is a qualified source readback for the existing readiness-loss evaluation. M04 receives the local request and uses its original cause for the existing one-decision lookup.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| original_cause | JsonObject | 1..1 | |
| case | JsonObject | 1..1 | |
| case_revision | JsonObject | 1..1 | |
| governing_plan_revision | JsonObject | 1..1 | |

## Schema

```json
{"type":"object","required":["occurred_at","original_cause","case","case_revision","governing_plan_revision"],"properties":{"occurred_at":{"type":"string","format":"date-time"},"original_cause":{"type":"object","title":"EventRef"},"case":{"type":"object","title":"Case"},"case_revision":{"type":"object","title":"Revision"},"governing_plan_revision":{"type":"object","title":"PlanRevision"}},"additionalProperties":false}
```
