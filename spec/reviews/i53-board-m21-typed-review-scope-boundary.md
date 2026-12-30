---
id: SR-158414
title: "Board handoff and adoption scope and authority assessment"
type: SpecReview
analysis: scope-boundary
scope: "FR-1584 and machine_m21"
review_set: subset
---

# Board handoff and adoption scope and authority assessment

## Summary

M12's Board transaction commits adoption and issues the sole E075. Its own assignment ledger confirms the earlier grant settlement. Only a distinctly bound transfer approval can be consumed at adoption. M21 reads that result without a second ownership write or grant spend, even if current evidence is unavailable. Relay authenticates original transport and recipient evidence. Runtime owns native session and wait facts. The offer carries declared role and task-kind references and the case's matching task kind.

### Review selection

- Scope: large, covering one cross-repository operating requirement, 18 source rows, 49 typed binding variants and 10 states.
- Methods: base, integrity, dependency, failure-domain and scope-boundary, with direct object and criterion-strength checks.
- Reason: the draft defines a shared interface and its cross-repository evidence and custody responsibilities.
- Skipped: other lenses are outside the selected boundaries. The module catalog contains a skeleton and no applicable active AssuranceProfile was found.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-005 | medium | The role and provider effect declarations still need approval in the owning specifications. | FR-1584-AC-1, SWM-1547 |
