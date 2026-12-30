---
id: M45-ReviewEvidence
title: "Qualified original review evidence binding"
type: value_object
object: value_object
---
# [M45-ReviewEvidence] Qualified original review evidence binding

## Qualification

An M45 guard may compare one or several independently owned facts. This typed binding names the exact review ID, round, protected before revision and frozen subject; its authority and original immutable records must match each individual binding in the machine. No binding grants the Board reader the named owner's authority.

| Kind | Original owner and checked evidence |
|---|---|
| `AssignmentAndEpoch` | M12 authoritative current assignment with exact independently applicable declaration, reviewer capability, epoch and case revision. |
| `NativeReservationOrOutcome` | Runtime M28 authenticated named child reservation, start, interruption or closure and bound original generation. The distinct native occurrence is retained. |
| `FrozenSubjectOrMovement` | Owning M43 batch and its full exact membership/heads record, or separate exact M06 freeze/provider readback for a non-Batch case. M43 does not supply provider execution or M02 design authority. |
| `FindingInventoryOrCarry` | M46 owns exact original complete finding projections and individual terminal or carry/discharge receipts. A partial list cannot establish completeness. |
| `SettledOrAbsentPostingCustody` | Original M31 tenant/case-scoped readback positively verifies no allocated original posting operation, or the same previously owned attempt has its completed terminal disposition and authoritative settled custody. A missing lookup is unknown. |
| `ReviewDecisionOrCustody` | M45 owns the exact current review state, matching live duty, accepted applied result or authorized supersession/withdrawal. Original M31 custody, Linear records and M46 evidence remain independent. |

The reader authenticates each referenced source separately. Each original binding remains attributable and binds its subject coordinates at a consistent exact compare. Unknown, conflicting or stale evidence does not become a positive binding.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| review | JsonObject | 1..1 | |
| review_round | JsonObject | 1..1 | |
| review_revision | JsonObject | 1..1 | |
| frozen_subject | JsonObject | 1..1 | |
| authority | JsonObject | 1..1 | |
| kind | String | 1..1 | |
| original_records | JsonObject | 1..* ordered | |
