---
id: M47-ConditionalMergeEffect
title: "Exact conditional merge effect permission"
type: value_object
object: value_object
---
# [M47-ConditionalMergeEffect] Exact conditional merge effect permission

M47-T016 permits one conditional provider write under the exact M31 lease and original attempt. The canonical E199 binds original scope, candidate repo/PR, target, pinned head, current actor capability, Assignment/epoch and generation. M31 atomically compares current lease, arm expiry and exact provider idempotency key, durably admits only the first dispatch and fences a second attempt. Preserve original attempt under replay. The adapter supplies actual conditional GitHub head matching. E005 is dispatch observation; independently qualified original outcome settles custody. Unconfirmed dispatch or provider result carries the same original scope into reconciliation.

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
| qualified_guard_snapshot | JsonObject | 1..1 | |
