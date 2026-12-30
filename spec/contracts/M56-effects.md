---
id: M56-effects
title: "M56 permitted effect contract"
type: value_object
object: value_object
---
# M56 permitted effects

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
| M56-T01 | Allocate observation ID; record requester, program revision, deadline |
| M56-T02 | The caller joins and will receive the same result (T08) |
| M56-T03 | Start M50 readings under one `RunContext` |
| M56-T04 | Attach each `Reading` with its coverage; a failed reading is attached as a named gap |
| M56-T05 | Freeze the evidence cut; the record is immutable from here |
| M56-T06 | Not included; they belong to the next observation |
| M56-T07 | Store verdict, reasons, actions, holds, lowest unfinished layer |
| M56-T08 | Return the result to the requester and every joined caller |
| M56-T09 | One transaction: write the observation and move the "current" pointer |
| M56-T10 | Write the observation as history; the current pointer does not move; the result stays valid for its requester |
| M56-T11 | Reap collectors; record what was collected and the cause; no verdict |
| M56-T12 | The caller has its result; nothing is published; the current pointer is untouched |
| M56-T13 | Return the stored record |
| M56-T14 | as T11 |
| M56-T15 | Preserve sealed evidence as history; retry return/publication only via recorded recovery; never reseal with new readings |
| M56-T16 | Exact duplicate returns receipt; stale revision refuses pointer movement and retains history |
