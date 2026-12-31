---
id: M57-effects
title: "M57 permitted effect contract"
type: value_object
object: value_object
---
# M57 permitted effects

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
| M57-T01 | Write the schedule record |
| M57-T02 | None. Typed refusal `invalid_declaration` or `duplicate_job` |
| M57-T03 | Replace the schedule; a run in progress keeps the revision it started under |
| M57-T04 | Atomically commit one due record and its stable canonical E244/outbox at the expected schedule revision; publish only the committed record; E244 (original post-commit fact) |
| M57-T05 | Retain actual failed/unknown evaluation evidence; no due record, E244, clock reset or claim. Typed result `evidence_unknown` names its missing owner fact; E464 (degraded, cause `schedule_evidence`) |
| M57-T06 | Create the run record with its claim |
| M57-T07 | None. Typed refusal `already_claimed` |
| M57-T08 | Record reason and retry time |
| M57-T09 | Restore Due only for the original deferred due instance; retain its period, due record, canonical E244/outbox and clock pins; no first-due reissue; none |
| M57-T10 | None |
| M57-T11 | Create the run; mark it late |
| M57-T12 | Atomically record the old period as missed and commit exactly one distinct successor due record/E244/outbox; no backfill unless declared; E244 (successor post-commit fact) |
| M57-T13 | Record the execution identity |
| M57-T14 | Release claim only on qualified loss; preserve latest schedule control revision: Disabled stays Disabled, otherwise Due |
| M57-T15 | Record exact successful run receipt. Apply schedule projection against latest control revision; never overwrite Disabled or captured run terms |
| M57-T16 | Record `no_completion_receipt` |
| M57-T17 | Keep failed run receipt and latest schedule control; retry requires enabled schedule and explicit remaining allowance |
| M57-T18 | Release claim only after worker proven gone; preserve disabled control while recording lost run receipt |
| M57-T19 | None. The run is reported as suspect |
| M57-T20 | None (deduplicated by event ID) |
| M57-T21 | None. Typed refusal `stale_run` |
| M57-T22 | None |
| M57-T23 | Stop issuing due events. A Claimed or Running run finishes and its receipt is recorded |
| M57-T24 | Recompute the next due time from the last receipt |
| M57-T25 | None. Typed refusal `not_owner` |
| M57-T26 | Recover only the original committed Due projection and pending publication with identical E244/outbox/period/deadline/clock pins; preserve current Disabled control, live claims, runs and custody; no new due or fresh G3; E244 (original pending publication only) |
| M57-T27 | Disable schedule record; retain current run claim until a completion receipt or supervisor-proven loss |
| M57-T28 | Return recorded receipt; no extra next-period creation |
| M57-T29 | Refuse update and preserve current declaration and live run terms |
| M57-T30 | Run remains Succeeded history; schedule stays Disabled if disabled, otherwise NotDue. Only explicit owner enable may leave Disabled |
| M57-T31 | Run stays Failed history; Disabled remains Disabled; enabled+G10 true selects Due, otherwise NotDue |

T04/T05/T09/T12/T26 effects require their corresponding G12–G15/actual unknown-evaluation and capture joins in [M57-due-record](ix://agent-ix/ix-board/M57-due-record). T04/T12 publish E244 only from the same committed due/outbox; T26 retries only that original pending publication; T09 emits no first-due E244. No row releases independent claim/run/custody or overwrites Disabled.
