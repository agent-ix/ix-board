---
id: M63-effects
title: "M63 permitted effect contract"
type: value_object
object: value_object
---
# M63 permitted effects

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
| M63-T01 | Write the forecast record with its population, ranges, baseline and exact declared population/source/profile revision (plan revision only for a plan-backed profile); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T02 | Refuse; record the refusal and the false guard |
| M63-T03 | Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T04 | Insert the issuer-qualified item terminal receipt into immutable outcome_set; derive items_ended from distinct population keys, never increment a counter; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T05 | Store actual outcomes; mark the forecast ready for scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T06 | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T07 | Store the voiding evidence; exclude the forecast from scoring; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T08 | Same; the items that already ended keep their recorded actuals; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T09 | Refuse; record a conflict |
| M63-T10 | No move; record the missing fact and its owner |
| M63-T11 | Refuse; record why |
| M63-T12 | No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast |
| M63-T13 | Refuse. An issued forecast is never changed; a re-plan issues a new forecast |
| M63-T14 | None |
| M63-T15 | Refuse the move; keep the event as late evidence |
| M63-T16 | None. If it differs, open a divergence (M32) and keep the stored state until reconciled |
| M63-T17 | Insert cancelled outcome under the same per-item key; derive ended count from set; exclude cancelled item from scoring; no duplicate increment; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M63-T18 | Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish |
| M63-T19 | Inert receipt; do not increment count, replace actuals or trigger maturity |
| M63-T20 | Preserve first receipt, block maturity and open M32 conflict |
