---
id: M52-effects
title: "M52 permitted effect contract"
type: value_object
object: value_object
---
# M52 permitted effects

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
| M52-T01 | Use the local allocation with a protected operator share |
| M52-T02 | Store capacity, effective remaining, reset time |
| M52-T03 | Safety refusal with the precise cause |
| M52-T04 | Background requests held; operator requests admitted |
| M52-T05 | All callers held |
| M52-T06 | none |
| M52-T07 | none |
| M52-T08 | none |
| M52-T09 | none |
| M52-T10 | Conservative local fallback |
| M52-T11 | Persist reset and next-eligible time; jitter for background recovery |
| M52-T12 | Store the evidence; backoff outlives the freshness horizon |
| M52-T13 | Start a new reset generation; outstanding reservations of the old window settle against it (M53) |
| M52-T14 | New reset generation |
| M52-T15 | Hold with `FallbackWindow`; one bounded operator refresh probe may re-establish server evidence if no backoff is known (T1 8.4) |
| M52-T16 | none |
| M52-T17 | Ignore for state; keep for the request record |
| M52-T18 | Hold caller; no reservation or provider request; name policy owner |
| M52-T19 | Recompute from persisted reservations, ignoring already settled identities; no refund from silence |
