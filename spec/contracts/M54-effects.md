---
id: M54-effects
title: "M54 permitted effect contract"
type: value_object
object: value_object
---
# M54 permitted effects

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
| M54-T01 | Read the required population in bounded pages; store pending continuation |
| M54-T02 | Upsert by exact entity key plus immutable provider fact/version identity; retain dated versions and stable downstream identity; continuation stores the same version cut |
| M54-T03 | none |
| M54-T04 | Keep continuation; watermark unchanged |
| M54-T05 | Drop the bad continuation; watermark unchanged |
| M54-T06 | Watermark unchanged; rows already stored stay (deduplicated by ID) |
| M54-T07 | Resume from the continuation |
| M54-T08 | Restart from the last committed watermark minus overlap |
| M54-T09 | One transaction: advance watermark to the completed observation's bound (not the command's finish time), record coverage |
| M54-T10 | Watermark unchanged; name the missing interval |
| M54-T11 | Watermark unchanged |
| M54-T12 | Read the update-ordered connection through the watermark with overlap (Linear delta overlap 60 s) |
| M54-T13 | Rotating revalidation in declared batches; never the full population in one run |
| M54-T14 | none |
| M54-T15 | Advance or confirm the watermark; record repaired coverage |
| M54-T16 | Keep the gap open; next repair batch retries |
| M54-T17 | Discard watermark and continuation; rows stay as dated history, not as current coverage |
| M54-T18 | Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003 |
| M54-T19 | none |
| M54-T20 | Retain previous watermark; open named coverage gap |
| M54-T21 | Keep committed watermark and independently stored positive rows; discard unverified continuation |
