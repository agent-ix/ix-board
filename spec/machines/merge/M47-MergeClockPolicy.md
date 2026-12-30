---
id: M47-MergeClockPolicy
title: "Merge clock policy"
type: value_object
object: value_object
---
# [M47-MergeClockPolicy] Merge clock policy

M47's original Board issuer, domain and E198 arm determine merge_intent_expiry. D-009 sets 10 minutes by default, with a governing owner override. M14 owns merge-duty/Held policy issuer, domain and scope and does not set a default. M31 owns the original uncertainty clock and domain for each exact attempt and M14 supplies exact reconciliation duty readback. Keep their original registered scope and absolute deadlines. Read M14 E085 as owned outcome, and cancel only by exact qualified clock settlement. Time evidence cannot close M31 custody.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| clock_issuer | String | 1..1 | |
| clock_domain | String | 1..1 | |
| clock_kind | String | 1..1 | |
| policy_revision | String | 1..1 | |
| absolute_deadline | String | 0..1 | |
