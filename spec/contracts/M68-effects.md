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
| M68-T18 | Atomically close with exact independent acceptance/custody and source terminal evidence. Recurring mode ensures its successor; one-shot mode stores the stable original-key M68 settlement acknowledgement and creates no successor |
| M68-T19 | Mark overdue. M14 opens one intervention for the duty owner |
| M68-T20 | Store the artifact, marked late |
| M68-T21 | Bind the role holder; stays Overdue |
| M68-T22 | Close lapsed with miss retained; reuse/ensure the already newer due instance by exact recurrence key, never create a duplicate or reset its deadline |
| M68-T23 | Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor |
| M68-T24 | Refuse: the work is done; accept or return it |
| M68-T25 | No move: nothing more is owed by the duty owner |
| M68-T26 | Retain original completed assessment as candidate evidence only; separate independent G68-8/T15 governs acceptance; Incomplete is not settlement |
| M68-T27 | None |
| M68-T28 | Refuse; keep as late evidence |
| M68-T29 | Unbind; the duty is assigned again to the successor by T04 |
| M68-T30 | Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms |
| M68-T31 | Refuse; due instances keep their captured terms |
| M68-T32 | Refuse only the unbound declaration; require current provisional D110 or explicit superseding owner policy; never guess lapse/carry |
| M68-T33 | Preserve outstanding duty and resume coverage; cancellation is not a waiver |

| Row | Exact one-shot effect boundary |
|---|---|
| M68-T34 | Compare original owner/key/terms, current requester grant, actual deadline/profile and the declared source admission fence for M70; no existing admission. Atomically store one admission and Due instance; no E243, recurring clock or successor |
| M68-T35 | Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return the original admission/claim/settlement or recorded refusal when found; otherwise return the qualified pre-creation no-admission or M70 frozen-cut scope readback. Both final paths require the same final_nonadmission proof; pending/unknown remains unresolved; no new duty effect |
| M68-T36 | Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline |
| M68-T37 | Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement |
| M68-T38 | Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor |
| M68-T39 | Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm |
| M68-T40 | Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation |
| M68-T41 | Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission |

## One-shot effect qualification

T04/T21 persist and route at most one original-key duty dispatch claim under exact current principal/task/case authority. Duplicate/uncertain claims are read/reconciled, not invoked again. T18/T23/T38 one-shot terminal commits atomically retain the stable M68 acknowledgement and exact original request/admission/instance/source terminal disposition, independent acceptance/waiver/cancellation proof and settled custody, with no successor/rearm. See M68-one-shot-duty for exact winner/readback/phase rules. Canonical wire fields and native issuer/custody authority stay unchanged.

## T38 clock retirement boundary

Only a successful T38 terminal commit may retain the exact original clock's irrevocable retirement fence and one stable M68-one-shot-cancel-settled fact/outbox alongside its existing acknowledgement. The fact observes that committed outcome; it grants no second waiver, event identity, workflow effect or custody release. The clock owner compares that original fence before admitting an expiry and recovers physical timer removal idempotently. The mixed input kind and rejected/unknown/foreign cancellation do not retire a clock.

## T34 original M70 agreed-method compare

For the actual M70 profile, T34's one protected admission compare reserves both canonical request-key identity and the exact original plan/revision + owning agreement record/revision + required-method definition/revision scope, and persists them with one duty/admission/clock. Original E281/issuer/outbox, method membership and frozen subject/source terms must match; aliases cannot create a second duty or retime it. The actual current M70 plan/no-retirement-fence compare and independent current requester grant remain mandatory. Exact scoped reads/collisions return the original authorized reference or refusal, not a new admission/assignment. The occupied scope or native retired marker survives terminal settlement/detail pruning; absence of detail never permits a new insert. No new provider effect, E274/E276 authority, recurrence or old-clock change is granted.
