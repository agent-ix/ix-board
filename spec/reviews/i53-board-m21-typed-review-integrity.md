---
id: SR-158411
title: "Board handoff and adoption integrity assessment"
type: SpecReview
analysis: integrity
scope: "FR-1584 and machine_m21"
review_set: subset
---

# Board handoff and adoption integrity assessment

## Summary

M12's Board adoption compares the named recipient, assignment epoch, session generation, case revision, original E101/E105 identities and exact immutable role and task-kind references. It verifies the existing assignment grant settlement and consumes only a distinct scoped transfer approval when required. M21 verifies committed E075 as a read-only projection. The matching and stale guards share one authenticated generation verdict, and the three durable offer origins arm the same exact P20 instance. Decline, withdrawal, expiry and supersession retain existing assignment custody.

E075 projection and replay check the original authenticated identity and content against the immutable M12 commitment before consulting any live admission source. A changed original identity or content supplies no replay. A stale or unavailable live source cannot erase the recorded disposition.

### Review selection

- Scope: large, covering one cross-repository operating requirement, 18 source rows, 49 typed binding variants and 10 states.
- Methods: base, integrity, dependency, failure-domain and scope-boundary, with direct object and criterion-strength checks.
- Reason: the draft defines a shared interface and its cross-repository evidence and custody responsibilities.
- Skipped: other lenses are outside the selected boundaries. The module catalog contains a skeleton and no applicable active AssuranceProfile was found.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-002 | high | The model requires guard-satisfaction witnesses for remaining conditional exits and a declared P20 on the exact current offer. | FR-1584-AC-2, D-056 |
