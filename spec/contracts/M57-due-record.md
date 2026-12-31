---
id: M57-due-record
title: "M57 original due record and readback"
type: value_object
object: value_object
---
# M57 original due record and readback

Normative local owner contract for M57-T04/T05/T09/T12/T26. Source baseline Board9674c27e25d87c8d7c8d12bd6bc902edf5114299; canonical scheduler events are dev-team147d889bc17669bcd0666ad73628d68a374fbe42 with approved FR-020 aba3ce767b18eb268c1bbbb18876d9297d0da7a9. This defines the local record/readback needed by the scheduler. It does not claim an installed native wire codec or redeclare E244.

## Properties

These are issuer-qualified references to the actual committed record and its original evidence, not embedded invented owner-wire fields. Each resolves its owning record's identity, exact revision/generation and scope.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| due_record | JsonObject | 1..1 | |
| schedule | JsonObject | 1..1 | |
| control | JsonObject | 1..1 | |
| period | JsonObject | 1..1 | |
| due_at | JsonObject | 1..1 | |
| deadline | JsonObject | 1..1 | |
| original_clock | JsonObject | 1..1 | |
| original_comparison | JsonObject | 1..1 | |
| original_authority | JsonObject | 1..1 | |
| original_cut | JsonObject | 1..1 | |
| original_E244 | JsonObject | 1..1 | |
| original_outbox | JsonObject | 1..1 | |
| prior_period | JsonObject | 0..1 | |

## Native input and capture contract

Existing [M57-internal](ix://agent-ix/ix-board/M57-internal) completion_row is exactly `due_evaluate`, `due_retry`, `due_successor` or `due_recover` for these rows. Its original evidence selects the discriminator; a caller string does not. Existing T30/T31 completion_row meanings remain independent.

- `due_evaluation` captures an actual owning scheduler/clock evaluation or failed attempt: exact job/declaration and control revision, operation/key, period, due/deadline, clock owner/instance/domain/generation, immutable arming event, captured limits and qualified elapsed comparison at the original evidence cut. For T05 it retains the actual attempted read and attributable failure/unknown proof, not fabricated schedule-store bytes, absence or successful elapsed comparison. Current native reader/handler authenticates the observation. A mere current wall time, delivery, replay or missing receipt is insufficient.
- `due_lookup` captures authoritative protected owner-key lookup and expected-revision compare under exclusive schedule/due-store serialization, including any prior pending writer/winner. The owning key binds exact job/declaration/period and original causal clock instance. An unresolved prior operation, unknown lookup or unqualified current absence cannot become a fresh absent record. A concurrent winner is read through its original record; changed content at its key is conflict. Stable record/E244/outbox identity is bound before visibility and survives lost acknowledgements.
- `due_record_readback` resolves this complete committed record and matches every required Property, original issuer/cut and exact canonical E244 bytes/identity/outbox. It is absent before first commit: T04 must not invent a committed revision or require a future readback as its own input. T12 separately reads the actual old period; its successor has not yet committed. The required canonical E244 fields remain job/due_at/period/deadline with original envelope; exact local decoding/inner owner types still need qualification. Unknown/unsupported mapping withholds only the dependent interpretation, never fills fields from delivery time.

## G12 first due — T04

Actual due_evaluate + G3, current enabled control, expected schedule/control revisions, current independent schedule-operation authority and native clock/store capability are required. Assigned work uses real current M12 role-definition/task-kind/exact-case pins and scoped grant; autonomous native scheduling uses its owning declaration and positive no-assignment proof. Names remain open data. Neither workflow title nor caller Boolean authorizes native clock/store issuance.

Under the protected lookup/compare, commit exactly one due record and stable original E244/outbox together. No canonical E244 may be published before this commit. Publication reads this original record, never reconstructs another due from a later delivery. Concurrent/stale evaluators cannot each create a record: the loser reloads the exact winner, returns its recorded outcome or enters original recovery. A lost response stays under the original operation/key; a retry cannot allocate a replacement identity or infer nonexecution from current absence. Different terms at one key remain conflict evidence. Existing record/unknown/in-flight evidence does not select T04 as fresh absent.

## T05 actual unknown evaluation

T05 retains the actual failed/unknown attempted evaluation with original native source/scope/key/clock/cut and current native handler authority. It does not require a renewed workflow grant to preserve this fact. It cannot commit a due record, publish E244, create a claim, start a clock, choose a successor or release custody. Original failure evidence may produce only its existing qualified E464 diagnostic. Missing fact/authority names remain explicit; failure is not absent schedule history.

## G13 same-period retry — T09

Require actual original E460 known retry time/clock expiry and the exact original committed due readback, enabled current control, current retry capability and no live claim/run. Preserve original period/due/deadline/E244/outbox; return its projection to Due once. Emit no first-due E244. The retry input has its own attributable causal observation, never a replacement original due fact. Unknown retry time cannot arm, and replay of the original expiry cannot create another retry effect. A live claim/run blocks this path independently of role authority.

## G14 qualified successor — T12

Require old committed due readback and qualified missed-period evidence, genuinely next declared window/clock evaluation, current enabled schedule/control and independent current successor authority, no live claim/run and protected successor-key compare. Commit the old missed disposition and one distinct successor due/E244/outbox together. `prior_period` is required for that successor. Preserve the old record, clock, miss and outbox history. No backfill unless explicitly declared. An old delivery, replay, retry or new current time alone cannot select the next period. Unknown old record, next-window comparison or competing writer holds the move.

If the original E244 is delivered before successor scheduling and redelivered afterward, both deliveries retain that old record/event/outbox. Recover any pending old publication from the old period's retained record; it cannot replace the successor's current Due projection, repeat the old miss or create another successor. Lost publication acknowledgement permits redelivery of the same original bytes, never another due commit or timer arm. Acknowledgement of either period remains bound to that period's own outbox.

## G15 original due recovery — T26

Require complete original committed due readback and current native handler/storage authority. Compare current protected control/claim/run: a Disabled schedule stays Disabled; a live or settled claim/run is not reset to Due or released, replaced or re-executed. Those outcomes remain under their original rows and custody proofs; this T26 Due move is inapplicable. The original source-state arms are eligible only when the original Due projection is applicable and no independent live/settled work contradicts it.

Recover that original Due projection and retry only its original still-pending E244 publication through identical canonical bytes, issuer-qualified event identity and outbox. If publication is acknowledged, return its original result with no publication effect. Lost acknowledgement may redeliver the same fact. No new due/period/event/outbox/claim, fresh G3 evaluation, grant spend, successor, elapsed proof, arming cause or timer is created. Original grant/definition pins are retained; no renewed old workflow grant is required. Current native handling permission cannot make a fresh action historical. Missing original committed record/readback is unknown, not a new schedule or empty-store fallback.

## Clock and proof joins

M57 `period` expiry routes to M57-internal due_evaluate or independently justified due_successor; `retry` routes only to due_retry. E244 is the post-commit canonical fact. `overdue` starts from its exact committed original E244/deadline/clock, regardless of publication or receipt time. Recovery reloads the original instance/generation/deadline; no live expiry or reset is emitted from replay. Existing claim-start/execution bounds, E461 future-control replacement and qualified loss/custody remain unchanged.

| Property / selector | Exact machine clause and operation join |
|---|---|
| due_evaluation + due_lookup; G3/G12 | Qualified_M57_T04_M57_internal_actor_2_5 / _6 and operations with the same names without Qualified_ |
| due_evaluation; actual unknown proof | Qualified_M57_T05_M57_internal_actor_2_7 / _8 and corresponding operations |
| due_evaluation + due_record_readback; G13 | Qualified_M57_T09_M57_internal_actor_2_14 and corresponding operation |
| all three captures; G14 | Qualified_M57_T12_M57_internal_actor_2_17 and corresponding operation |
| due_record_readback only; G15 | Qualified_M57_T26_M57_internal_actor_2_50 / _51 / _52 / _53 and corresponding operations |

Each joins the matching M57-effects row and this guard evidence URI. All capture Properties are optional in the general subject but explicitly required in their named clause. Actual evidence derivation is mandatory beyond presence; unknown cannot become a true eligible_M57_Tnn value. Original actor/context/phase authority is independently qualified through EVIDENCE-AUTHORITY. No capture or model result is runtime permission.

## Invariants

One owner period/causal-clock key has one committed original due/E244/outbox. Due state, publication state and run custody are independent records. Publication cannot precede the first commit; recovery/delivery cannot create a second commit or re-date the original clock. A retry preserves its period; a successor requires actual next-window evidence and a distinct key. Failure/unknown evidence never manufactures an original record. Current control changes cannot erase original facts, revive Disabled or release live work. Native wire encoding and future adapter conformance remain separate implementation qualifications.
