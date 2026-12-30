---
id: M64-effects
title: "M64 permitted effect contract"
type: value_object
object: value_object
---
# M64 permitted effects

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
| M64-T01 | Register the series, its source, period and freshness limit |
| M64-T02 | Open the period's sample set under the run id |
| M64-T03 | Same, for a capacity campaign |
| M64-T04 | Append the samples |
| M64-T05 | Refuse the samples; count the refusal in coverage |
| M64-T06 | Do not append; record a coverage gap |
| M64-T07 | Seal the sample set |
| M64-T08 | Seal the sample set with its named gaps |
| M64-T09 | Keep any samples as evidence, not as a result |
| M64-T10 | Seal as T07 or T08 |
| M64-T11 | No move. M14 opens the intervention for the series owner |
| M64-T12 | Persist immutable publication_attempt binding series, period, sealed sample_set_revision, evidence cut, original collected_at/expires_at, exact target and target ordering/CAS revision |
| M64-T13 | Same exact attempt binding as T12; preserve Partial status and named gaps |
| M64-T14 | Record target receipt for this immutable attempt; historical publication cannot replace a newer current period or refresh collected_at/expires_at; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M64-T15 | Record the cause; the sealed samples stay available for a new attempt identity |
| M64-T16 | Read the exact attempt target/version/sealed payload back; only exact G64-8 can complete. Unknown/conflict stays Publishing and prohibits a second write |
| M64-T17 | Mark the period no longer current; the data stays readable as history |
| M64-T18 | Record that the period was never published |
| M64-T19 | No move; the run still owns the period. The reading shows as stale to consumers (M65) |
| M64-T20 | Annotate the series; no state change. E244 and E245 move M57, not this machine |
| M64-T21 | Resume the same sample set |
| M64-T22 | Refuse; M57's claim is exclusive |
| M64-T23 | Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period |
| M64-T24 | None |
| M64-T25 | Preserve samples as evidence; record cancelled cause; new attempt needs new run identity |
| M64-T26 | Read target by publication identity before any rewrite; never infer absent from timeout |
