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

This machine-local Board input has no numbered catalogue allocation. The Board planning controller binds the exact original issuer-qualified cause and protected affected-case and governing-plan lookup. The lookup supplies the authoritative case, its immutable revision, the governing plan revision and the affected membership. Request fields identify readback scope and supply no guard facts or publish authority. Reuse the original cause identity on duplicate or reordered delivery. Where both M04 and M06 route the same original cause for this case and case revision, resolve one original readiness decision. Raw tracker or planner input cannot impersonate this scoped invocation.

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
