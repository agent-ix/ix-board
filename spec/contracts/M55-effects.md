---
id: M55-effects
title: "M55 permitted effect contract"
type: value_object
object: value_object
---
# M55 permitted effects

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
| M55-T01 | Read one bounded batch from the cursor |
| M55-T02 | none |
| M55-T03 | Append the gap as a journal fact; dependent projections are marked incomplete for the interval; request append, with E240 issued solely by journal stage A |
| M55-T04 | Decode through the versioned decoder into the catalogue event (mapping below) |
| M55-T05 | The rejected record is kept in a rejected-input table with its cause; it is never appended and never moves a case |
| M55-T06 | Append the original conflict as a journal fact; stop only this stream prefix; supply original competing records to M32 for its separate classification/occurrence. M55 issues no E211; E240 remains solely stage A |
| M55-T07 | none |
| M55-T08 | Return existing append sequences and dispositions; advance cursor only under G55.6 stage C. A duplicate with missing stage B must enter Folding through T24 |
| M55-T09 | Atomically append immutable batch facts, sequence, original model revision, original evidence cut and decision-input references. Do not move source cursor or case projection in stage A |
| M55-T10 | Cursor unchanged; the batch is read again next time |
| M55-T11 | Read the original owning decision/commit and, for a case move, original M29 E161/outbox identity; atomically checkpoint only its exact journal projection, original cut/source, pre/post case revision and move key. M31 proof is required only for its protected move. No case decision, second E161 or provider effect is issued by folding |
| M55-T12 | Atomically retain the fact and exact original owner refusal/block/unknown reason and cut in its journal disposition checkpoint; no case move or E211. Missing accepted-decision readback remains unresolved stage B, not this completed disposition; later evidence requires a new causal event |
| M55-T13 | Atomically advance source cursor/checkpoint to that fully disposed prefix; no cursor can outrun a missing projection or refusal checkpoint |
| M55-T14 | Resume A only for absent facts, B for appended-but-undisposed facts, C only for fully disposed prefix. A committed move/disposition is never applied twice |
| M55-T15 | none |
| M55-T16 | Authenticate and retain M54’s scoped E239 receipt. Clear only its matching interval. Emit no E239 and request no resume append. FR-088 separately gates the aggregate Repo marker on every open cut. AC-32 permits prospective freshness only after a qualified disposition and new sealed post-action cut. Never clear the unscoped historical gap. |
| M55-T17 | Gap stays open and visible |
| M55-T18 | Append the outcome; resume from the conflicting position; request append, with E240 issued solely by journal stage A |
| M55-T19 | Read the journal only; build a separate projection; no live effect, no intent, no cursor change |
| M55-T20 | Return the projection and its coverage; compare with the live projection when asked |
| M55-T21 | Result carries partial coverage; it is not a reproduced history |
| M55-T22 | Cursor kept as history |
| M55-T23 | These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A |
| M55-T24 | Resume missing original-cut folds by immutable event/subject/move key; never skip projection because append identity already exists |
| M55-T25 | Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage |
| M55-T26 | Refuse commit; reload committed facts before bounded retry; no overwrite |
| M55-T27 | Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move |
