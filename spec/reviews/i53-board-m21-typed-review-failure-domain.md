---
id: SR-158413
title: "Board handoff and adoption failure domain assessment"
type: SpecReview
analysis: failure-domain
scope: "FR-1584 and machine_m21"
review_set: subset
---

# Board handoff and adoption failure domain assessment

## Summary

FSL 0.4.1 checked the existing 3,072 one-offer admission combinations and named sequences for duplicate Acted delivery, a competing offer, withdrawal and rebind after acceptance, early, stale and cancelled expiry, each of the three opening paths and replay of an already committed adoption. The intact model returned true. The wrong-recipient, early-expiry and wrong-offer mutations each returned false. The model abstracts receipt identities and assumes a serialized Board compare-and-swap. Provider conformance and complete interleaving coverage need separate evidence.

### Review selection

- Scope: large, covering one cross-repository operating requirement, 18 source rows, 47 typed binding variants and 10 states.
- Methods: base, integrity, dependency, failure-domain and scope-boundary, with direct object and criterion-strength checks.
- Reason: the draft defines a shared interface and its cross-repository evidence and custody responsibilities.
- Skipped: other lenses are outside the selected boundaries. The module catalog contains a skeleton and no applicable active AssuranceProfile was found.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-004 | high | No timeout or transport-only receipt may commit a handoff. Establish the actual P20 policy and its guard witnesses. | FR-1584-AC-2, FR-1584-AC-4 |
