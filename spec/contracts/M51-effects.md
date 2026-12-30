---
id: M51-effects
title: "M51 permitted effect contract"
type: value_object
object: value_object
---
# M51 permitted effects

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
| M51-T01 | Insert `source_refresh_claims` row with owner, generation, expiry |
| M51-T02 | Caller waits, bounded; then re-reads the key (M50-T12) |
| M51-T03 | Network read with no SQLite transaction open |
| M51-T04 | Delete claim; prior observation stays |
| M51-T05 | Delete claim |
| M51-T06 | Store that fact under its own key; enumeration stays incomplete |
| M51-T07 | One transaction: write payload, provider revision, time, coverage; keep generation |
| M51-T08 | Do not publish or return as authoritative Fresh. Only an explicitly dated DisplayWithin result may survive; current authority requires a new qualified generation read |
| M51-T09 | No publication of the projection |
| M51-T10 | Record failed refresh and cause; prior keeps its original timestamp |
| M51-T11 | Record cause |
| M51-T12 | Another process may claim |
| M51-T13 | Delete claim |
| M51-T14 | none |
| M51-T15 | Generation becomes g+1 for this key and its derived facts only |
| M51-T16 | Start the bounded verification read (purpose Verification) |
| M51-T17 | Write verified generation |
| M51-T18 | Record stays dirty; other keys stay usable |
| M51-T19 | Bounded repair read |
| M51-T20 | Delete claim |
| M51-T21 | Row unreadable under the new identity; never imported as fresh |
| M51-T22 | none |
| M51-T23 | Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh |
| M51-T24 | Refuse publication; preserve current pointer and evidence |
