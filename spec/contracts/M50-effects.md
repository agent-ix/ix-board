---
id: M50-effects
title: "M50 permitted effect contract"
type: value_object
object: value_object
---
# M50 permitted effects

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
| M50-T01 | Create `source_attempts` row |
| M50-T02 | Record refusal; no dispatch |
| M50-T03 | Read cache key, no network |
| M50-T04 | Record unfinished work for continuation |
| M50-T05 | Return `Fresh`; charge no request |
| M50-T06 | none |
| M50-T07 | Keep the old observation as the stale candidate |
| M50-T08 | Old observation is not a stale candidate when it is invalid; a Dirty one may be shown only under `DisplayWithin` |
| M50-T09 | Return `Unavailable(Failed)` |
| M50-T10 | Ask M51 for the refresh claim, then M53 for a reservation |
| M50-T11 | Name the missing fact and the next eligible refresh |
| M50-T12 | Release wait; no request |
| M50-T13 | Hold reservation |
| M50-T14 | Return `Held` with retry time |
| M50-T15 | Persist continuation or dirty work list |
| M50-T16 | none |
| M50-T17 | Dispatch exactly one request per reservation |
| M50-T18 | Release reservation unspent (M53 Expired) |
| M50-T19 | New reservation per further page through M53; independently keyed positive facts may be stored (T1 4.4) |
| M50-T20 | none |
| M50-T21 | Cancel and reap the request; M53 settles it Uncertain |
| M50-T22 | Never replace a complete cached snapshot |
| M50-T23 | none |
| M50-T24 | Store continuation separately from the last successful watermark |
| M50-T25 | M52 enters ServerBackoff |
| M50-T26 | none |
| M50-T27 | Per-entity results returned as a `Batch` with gaps named |
| M50-T28 | none |
| M50-T29 | Return `Fresh` |
| M50-T30 | Refuse cache publication and authoritative FreshComplete/FreshPositive return. Return Unavailable(Superseded); only DisplayWithin may receive explicitly dated stale history with generation conflict |
| M50-T31 | Value is not returned as Fresh |
| M50-T32 | Reap subprocess; settle or mark Uncertain in M53; release claim |
| M50-T33 | Return the recorded result; no second dispatch |
| M50-T34 | Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery |
