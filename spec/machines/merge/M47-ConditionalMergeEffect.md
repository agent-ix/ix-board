---
id: M47-ConditionalMergeEffect
title: "Exact conditional merge effect permission"
type: value_object
object: value_object
---
# [M47-ConditionalMergeEffect] Exact conditional merge effect permission

M47-T016 permits one conditional provider write under the exact M31 lease and original attempt. The canonical E199 binds original scope, candidate repo/PR, target, pinned head, current actor capability, Assignment/epoch and generation. `qualified_guard_snapshot` resolves the original protected E199 owner decision and its immutable [M47-MergeGuardEvidence](M47-MergeGuardEvidence.md) cut, including every required owner record/revision/fence. M31 admission retains that join and T10 independently compares its currentness with the current lease, arm expiry, authority and exact provider idempotency key before durably spending only the first claim. An unresolved join or failed revision/fence comparison holds with zero fresh calls. A stored accepted E198 or cached guard Boolean does not satisfy it.

Preserve the original decision, intent, reservation, attempt and spend receipt under replay. A separately qualified current decision for an unused intent never grants a second claim. The adapter supplies actual conditional GitHub head matching. E005 is dispatch observation; independently qualified original outcome settles custody. Unconfirmed dispatch or provider result carries the same original scope into reconciliation; later evidence withdrawal cannot release or retry a possibly spent claim.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intent | JsonObject | 1..1 | |
| lease | JsonObject | 1..1 | |
| attempt | JsonObject | 1..1 | |
| provider_key | String | 1..1 | |
| candidate | JsonObject | 1..1 | |
| assignment | JsonObject | 1..1 | |
| authorization_clock | JsonObject | 1..1 | |
| qualified_guard_snapshot | JsonObject | 1..1 | Exact protected E199 owner decision and M47-MergeGuardEvidence cut, resolved and compared through the original M31 admission/claim chain. |
