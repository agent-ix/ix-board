---
id: AssignmentIssuanceBasis
title: "Original binding assignment issuance"
type: value_object
object: value_object
---
# [AssignmentIssuanceBasis] Original binding assignment issuance

The Board records this immutable owning evidence once with the binding Assignment commit. It pins the issuing Coordinator authority, original operation, program scope and exact bound role, task kind, case, order revision and issued epoch coordinates. Resolve by the protected original lookup, including after uncertain delivery or replay. Issuance is binding at this commit. Native adoption and case activation remain distinct.

The issuing route is either `coordinator_direct` or `offered_transfer`. A direct Coordinator issuance, including a directed replacement, is qualified by the Coordinator authority and applicable original custody and grant dispositions. No offer or recipient consent is sought. An offered lane-to-lane transfer additionally requires the exact earlier independent M21 E105 for that real handoff, successor lane, transfer scope and affirmative recipient act. The issuer verifies and records that original receipt before committing successor ownership. The `offered_handoff_receipt` field is required exactly when the route is `offered_transfer`. It is absent for `coordinator_direct` and cannot satisfy native uptake. Preserve the old fence and outstanding custody checks. The route cannot be reclassified by a later recipient message. Unknown or conflicting route evidence supplies no new authority.

An issued successor can subsequently start a native turn bound to that exact issued Assignment and acknowledge under original Runtime E333. The binding separately declares `native_binding` or `relay_routed` delivery. The latter independently verifies original transport and required E101 at adoption. A native binding needs no transport receipt, and missing Relay proof cannot alter the declared delivery route. E075 adoption reads this issuance basis without issuing or spending again. It does not turn an existing binding into an accepted offer.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| issuing_route | String | 1..1 | |
| delivery_route | String | 1..1 | |
| coordinator_authority | JsonObject | 1..1 | |
| original_operation | JsonObject | 1..1 | |
| issued_scope | JsonObject | 1..1 | |
| offered_handoff_receipt | JsonObject | 0..1 | |
