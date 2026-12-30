---
id: M68-effects
title: "M68 permitted effect contract"
type: value_object
object: value_object
---
# M68 permitted effects

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| transition_binding | String | 1..1 | |
| subject_reference | JsonObject | 1..1 | |
| expected_revision | Integer | 1..1 | min: 0 |
| authority_receipt | JsonObject | 1..1 | |
| original_event | String | 1..1 | |

## Effect scope

A reference to this contract is qualified by the exact operating transition_binding and original Mnn-Tnn decision row below. It permits only that row's effects for its current subject/revision after its full guard and authority are established; it grants no sibling effects. No effect is enabled by this artifact's presence or by a named interface alone. M31 alone executes protected external provider effects. authority_receipt resolves the exact phase-qualified EVIDENCE-AUTHORITY binding and selected local capability/issuer slot. New actions need current declared-role/task-kind/case grant evidence where applicable; an autonomous native operation needs positive owning no-assignment proof. Recorded-fact handling keeps original issuer/cut/decision pins under current native handler authority and permits only original receipt/reconciliation/checkpoint recovery, never a new workflow/provider effect. A later grant or role name cannot reinterpret an old fact. Owner-profile-required epoch/adoption/custody evidence remains independent; delivery or acknowledgement is not a universal grant.

| Row | Exact effect boundary |
|---|---|
| M68-T01 | Create the next instance of the duty |
| M68-T02 | Refuse the declaration (unqualified role/task-kind/case binding, both an interval and clock times, no artifact named) |
| M68-T03 | Mark the instance due with its deadline |
| M68-T04 | Bind the instance to the qualified current role/task-kind/case principal under its exact governing declaration and applicable assignment; show it in that declared role's obligations (M11, M07) |
| M68-T05 | No move; record that the role is unstaffed. The clock continues |
| M68-T06 | Record the start |
| M68-T07 | Record the wait id |
| M68-T08 | Clear the wait |
| M68-T09 | Refuse |
| M68-T10 | Store the artifact reference and the time done |
| M68-T11 | Same (the start was not recorded separately; the submission stands for both) |
| M68-T12 | Refuse |
| M68-T13 | Refuse for this deadline; the record may match another instance |
| M68-T14 | Record the failed attempt; the duty is still owed |
| M68-T15 | Record acceptance and its evidence |
| M68-T16 | Record the reason; the duty is owed again under the same instance |
| M68-T17 | Refuse; name the missing evidence |
| M68-T18 | Atomically close this instance and idempotently ensure its declaration-derived successor key; terminal outcome is done/done_late, not recurrence authority removal |
| M68-T19 | Mark overdue. M14 opens one intervention for the duty owner |
| M68-T20 | Store the artifact, marked late |
| M68-T21 | Bind the role holder; stays Overdue |
| M68-T22 | Close lapsed with miss retained; reuse/ensure the already newer due instance by exact recurrence key, never create a duplicate or reset its deadline |
| M68-T23 | Atomically record waiver and withdraw this instance's M14 intervention; idempotently ensure the next instance under the still-enabled declaration. Waiver never revokes recurrence |
| M68-T24 | Refuse: the work is done; accept or return it |
| M68-T25 | No move: nothing more is owed by the duty owner |
| M68-T26 | Treated as the acceptance evidence for T15 |
| M68-T27 | None |
| M68-T28 | Refuse; keep as late evidence |
| M68-T29 | Unbind; the duty is assigned again to the successor by T04 |
| M68-T30 | Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms |
| M68-T31 | Refuse; due instances keep their captured terms |
| M68-T32 | Refuse only the unbound declaration; require current provisional D110 or explicit superseding owner policy; never guess lapse/carry |
| M68-T33 | Preserve outstanding duty and resume coverage; cancellation is not a waiver |
