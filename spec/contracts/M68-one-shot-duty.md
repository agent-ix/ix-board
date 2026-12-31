---
id: M68-one-shot-duty
title: "M68 one-shot duty admission and settlement"
type: value_object
object: value_object
relationships:
  - type: references
    target: ix://agent-ix/ix-board/M68-m70-method-scope
  - type: references
    target: ix://agent-ix/ix-board/M74-release-duty-request
  - type: references
    target: ix://agent-ix/ix-board/machine_m74
  - type: references
    target: ix://agent-ix/ix-board/E508
  - type: references
    target: ix://agent-ix/dev-team/E273
  - type: references
    target: ix://agent-ix/dev-team/E319
  - type: references
    target: ix://agent-ix/ix-board/M68-one-shot-disposition
  - type: references
    target: ix://agent-ix/ix-board/M68-one-shot-absence
---
# M68 one-shot duty admission and settlement

This M68-owned local protocol admits one obligation from one protected request. It allocates no numbered catalogue kind and no workflow role/task/case definition. It uses the existing M68 states, native controller slots, principal profiles, independent acceptance and custody rules. A one-shot is immediately eligible for dispatch after admission; its absolute deadline is captured, not derived from a recurring E243, period or interval. No E243, recurring E244, successor, replacement request or rearm is manufactured.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| request_key | String | 1..1 | minLength: 1 |
| request_owner | JsonObject | 1..1 | |
| original_request | JsonObject | 1..1 | |
| request_revision | JsonObject | 1..1 | |
| purpose_definition | JsonObject | 1..1 | |
| declared_scope | JsonObject | 1..1 | |
| governing_scope_definition | JsonObject | 0..1 | |
| m70_method_scope | JsonObject | 0..1 | |
| requester_authority | JsonObject | 1..1 | |
| duty_definition | JsonObject | 1..1 | |
| principal_profile | JsonObject | 1..1 | |
| receiver_profile | JsonObject | 1..1 | |
| declared_deadline | JsonObject | 1..1 | |
| admission | JsonObject | 0..1 | |
| duty_instance | JsonObject | 0..1 | |
| owner_outcome | JsonObject | 0..1 | |
| custody_disposition | JsonObject | 0..1 | |
| cancellation | JsonObject | 0..1 | |
| settlement | JsonObject | 0..1 | |

## Request and admission

The immutable comparison tuple is issuer-qualified request_owner, request_key, original_request identity/revision and complete terms: purpose_definition, declared_scope, requester_authority at issuance, duty_definition, principal_profile, receiver_profile and declared_deadline. declared_scope contains the real case/revision, role definition/revision and task-kind definition/revision with compatible scope and applicable M12 Assignment/AssignmentCaseBinding; autonomous scope requires positive owner no-assignment proof. These are owner-qualified references, not a second nested wire schema. The duty definition declares the completion artifact/outcome mapping, independent accepting capability, compatible principal/lifecycle profile and cancellation authority. No caller role title, Boolean or service mode supplies a definition, grant, native identity or independence.

New admission requires the authenticated requester and current independent scoped grant under EVIDENCE-AUTHORITY, an actual protected original request and verified owner definition pins. M68 atomically compares the tuple and unused unique key, allocates one issuer-qualified duty instance, captures the original admission revision/cut and deadline pin, and stores one admission disposition. It enters Due. Scheduled is the existing pre-creation projection only: an unadmitted request creates no actual duty. A request already past its verified deadline is admitted with the same original deadline and immediately receives the exact overdue observation; no fresh deadline is granted. Unavailable/unsupported clock comparison holds admission, never assumes it is in time.

declared_deadline resolves the original policy/revision, absolute instant, clock authority/domain and stable instance/arming-cause pin. It is mandatory before admission. No fallback duration or conversion between unsupported domains is allowed. The one deadline is owned by the Board obligation controller under the actual policy; its expiry is a local deadline input for this exact admission, not a recurring schedule event. Due admission starts no periodic clock. Original event occurrence is preserved separately from observation and reception under FR023.

An exact duplicate returns the original admission or settlement, including after grant revocation, under current native read authority and original issuance proof. Same owner/key with any changed term is conflict; it cannot allocate, overwrite, reset the deadline or dispatch again. A new case revision, successor release candidate, repeated delivery, retry or restart does not change that original tuple. Fresh work needing changed terms requires a separately authorized, independently keyed request after old custody is accounted for.

## Published release request projection

The source is Board main041c28f9 [M74-release-duty-request](../machines/release/release-duty-request.md). Map request_key exactly; original_request points to that protected record/revision; original_open is the exact issuer-qualified E508; release and opening_candidate_revision remain the original release/opening candidate; declared_scope retains the original program revision where applicable, duty purpose, beneficiary/role and release lane; requester_authority retains the original protected issuance proof. declared_deadline is the source's exact declared_deadline, now required to qualify receiving admission. Missing source deadline holds only this request. The owning duty/profile definitions supply their actual references separately; this projection adds no fields to M74's source record.

Admission and settlement compare original E508, original request_key and opening scope even when the release candidate later advances. E274 alone proves neither admission nor settlement. Confirmed readback joins the original exact M74 terminal disposition and required publication receipts. It supplies a completion artifact for the declared receiver; it is not self-acceptance. Withdrawn alone supplies no waiver: the independently authorized cancellation route must prove the original withdrawal, settled/absent protected effects and cancellation authority before M68 can waive.

## M68-owned one-shot assessment request profile

For an actual M70 agreed-method purpose, the mandatory [original M70 scope profile](M68-m70-method-scope.md) additionally binds original E281 and owning agreement record/revision/outbox, original approved method membership and the durable one-duty-per-agreed-method reservation across all request aliases. The governing authenticated source/duty/task definition selects it; a caller cannot downgrade to generic admission. A requester may use this receiver protocol for another actually declared exact assessment/qualification purpose. M68 captures the authenticated requester's protected original request with its stable key and exact assessment plan/revision, governed subject/revision, required method and original run/admission identity where the purpose selects a run. The actual duty definition maps that scope to a qualified result/artifact and independent receiver; changing the plan, subject, method or run is conflicting terms, not a replacement of the request. This is M68's normative receiving profile; it attributes no duty-request artifact or issuer authority to M76.

When the source is the Quoin M70 per-method request, T34 compares its current protected plan version, active applicable phase and absence of the retirement fence at the same protected admission boundary that compares the original tuple, claims the key and records the duty. This compare serializes with M70's first retirement capture. A read made before the admission transaction, stale plan, existing fence or a receiver without that protected comparison qualifies no new admission. If admission wins, the durable original admission is visible to the retirement cut. If retirement wins, the original key cannot gain a later admission. The historical key-read path can still read an admission that already won.

At shared origin/main147d889b, M76 publishes E319 only from its original frozen result and verified fixture cleanup/authorized transfer. Receiving that original E319 requires the exact run, plan/subject revisions, outcome/limits/evidence, original outbox and custody disposition, with its qualified source codec. It supplies no automatic duty credit, acceptance, fit or waiver. A Failed/Inconclusive result can count as a completed performance only if the actual duty definition expressly accepts that result artifact; it never means assessment fitness. Unsupported source projection is held specifically. Producer adoption of this original-key request/settlement join is not claimed.

M67's separate actual completed E273 can supply acceptance evidence under the existing T26/T15 receiver guard only for the exact admitted assessment scope and independently authorized completion; Incomplete is not settlement. M68's authorized receiver/controller owns its acceptance. Neither a request, E272 submission, E319 readback nor E273 from another plan/run can issue that result.

## Dispatch and completion

The original admission/duty identity is retained through existing T04/T21 principal binding and T06/start, submission, wait and retirement guards. Fresh dispatch still requires current case/role/task grant and the actual owner-pinned Runtime-session or service-instance profile. No-assignment proof, native lifecycle identity/generation, applicable session/epoch/seat, and genuine M24 wait/custody remain independent. One active original duty dispatch/attempt reservation per admitted key is compared and persisted before routing work. A repeated request/claim returns its original claim; an uncertain dispatch is read/reconciled, never retried as a second invocation. A new attempt on the same duty requires verified prior attempt settlement and current ordinary admission; it cannot reset the request or deadline.

A qualified owner terminal outcome is joined to original request/admission, exact instance and expected revision under T37 and stored as the completion artifact. For a genuine Waiting instance, actual Runtime/wait custody must first be settled by its owning route, which returns to InProgress; a terminal receipt cannot invent the missing wait release. Submission remains Submitted until the independently authorized receiver supplies exact acceptance via G68-8/T15 or qualified T26. Returned work keeps the original key/deadline. E275 without the exact independent receiver outcome does not settle it.

## Cancellation and winner

T38 requires original request/admission/instance, exact independently authorized cancellation record, current protected cancellation capability and verified no unresolved provider/assignment/wait custody or an actual authorized transfer. Caller cancellation, M74 withdrawal or an E276 name alone is insufficient. Compare the original protected cancellation commit sequence and owner-clock proof with the original deadline/expiry admission fence. A cancellation can win this route only with verified commit before the captured deadline and before any already admitted expiry/terminal winner. Equality or unknown ordering does not prove cancellation wins. An expiry that already won preserves Overdue and the miss; it never resets the deadline or grants cancellation. A distinct later owner-waiver under T23 may settle it with its original overdue history retained.

Outcome and cancellation commands are serialized by expected instance revision and unique original command key. Only the first eligible protected disposition commits; a loser returns the original winner and reason without another submission/waiver or effect. Deadline expiry is nonterminal: completed late work still needs independent acceptance. Cancellation cannot settle an already Submitted/Accepted outcome through T38. Unknown effect/custody or unreadable winner holds only that operation under the same key.

## Settlement and recovery

For one-shot Accepted→Closed or authorized Waived, M68 atomically commits the exact terminal duty outcome, original admission and request tuple in M68-one-shot-disposition, original acceptance or cancellation/waiver evidence, deadline/miss disposition, verified custody, resulting instance revision and one stable settlement acknowledgement. The acknowledgement is a local M68 disposition, not E275/E276 or a new catalogue event. Original E494 remains the controller's closure observation where applicable. No successor is created for any one-shot terminal result.

An authorized reader supplies the original protected owner/key, request terms and scope. A matching row returns the original admission, current unresolved duty or immutable settlement with its original outbox identity. With no row, a complete authoritative index cut can return the scoped [no-admission result](M68-one-shot-absence.md). A comparison proving a prior fence against all later application is required for final nonadmission. If the index is unreadable or original application is uncertain, return unresolved. Cross-scope lookup refuses without leaking another duty. No new request, instance, dispatch or deadline follows from silence. Exact repeats are inert, conflicting terms are refused, stale expected revisions reload the original winner, and all historical records retain original issuer/cut/pins under current native handling permission. No old workflow grant is renewed by replay.

## Exclusive command projection

one_shot_command_class is derived from authenticated input kind, original owner/key/terms, authoritative command history and actual phase before row selection. It is exactly one of new_admission (T34), original_key_read (T35, including exact already-recorded command repeats), refusal (T36), owner_outcome (T37), cancel (T38), deadline (T39), start (T40), attempt_ended (T41). An exact repeat is resolved before fresh action eligibility; conflicting terms never become a new admission. Fresh ineligible/unsupported/unknown/stale commands select refusal, with no action effects; no action class qualifies when its evidence is unknown. The typed clauses compare this mutually exclusive class as well as row eligibility, actor, phase and revision. Caller fields cannot choose it. A diagnostic refusal of an unqualified request may occur outside any qualified state move under current native handling permission; a qualified T36 records only that native refusal/observation and never authenticates the rejected caller's claim or grants new effects.

## Typed retirement for local cancellation

Each successful T38 arm atomically retains the original clock retirement fence and one stable M68-one-shot-cancel-settled fact/outbox reference in clock_retirement_fact with the original settlement/acknowledgement. The fact resolves that exact committed original request/key/admission/instance, terminal revision/Waived outcome, clock owner/identity/instance/domain/arming cause/deadline and protected winner/custody. It is the local typed one_shot_deadline.cancel_on target. No mixed M68-one-shot-input command is a cancellation reference. The clock owner checks the original fence before admitting expiry; a prior winning terminal commit prevents a later state-changing expiry, even when fact delivery is lost. Recover physical timer removal and the same original outbox fact idempotently, with no deadline reset or rearm. T18/E494 and accepted T23/E276 still qualify only their exact original terminal record; refused E276, submission/candidate, read, start, deadline and attempt-end do not retire. Current native handling of original retirement uses original grant/cut, not a renewed cancellation grant, and never releases independent custody.

## M70 cardinality and original agreement join

For the M70 profile, both fresh T34 admission and its request-key reservation participate in the same protected unique compare of the original plan/revision + original owning agreement record/revision + approved method definition/revision. Validate original E281 event/issuer/outbox and frozen subject pins against that agreement without adding them as aliasable dimensions. Membership is read from the complete original agreed set, never a caller/latest registry. A fresh admission must also qualify the real M70 current protected plan version and absence of its pending-retirement fence through its governing compare; inability to participate holds new admission. Exact native historical reads use original pins after parent retirement and do not require renewing that old plan/grant.

The method-scope reservation is permanent for that original agreed method: terminal settlement, waived/cancelled outcome, request expiry, detail pruning or replay cannot make it unused. Retain at least the exact tuple, canonical request/duty/admission and original owner/readback references as a native retired-scope marker if detail is pruned. Missing payload or coverage is unknown, never proof of absence or permission for a fresh alias. Authorized scope lookup returns the original reference/disposition; full settlement still needs its exact independent acceptance/waiver/custody evidence. Changed agreement/plan/method under the same request key conflicts; a truly new agreement/revision requires a separate actual owner source/current admission and never overwrites prior duty/custody/history. No E281, Quoin intent or parent retirement emits M68 E274/E276 or grants waiver, acceptance, recurrence or rearm.

## M70 no-instance retirement verdict

[M68-m70-scope-readback](M68-m70-scope-readback.md) separately distinguishes pending/unknown no-instance from affirmative final_nonadmission. Its scope result and the pre-creation M68-one-shot-absence result project this single final verdict only with BOTH exact no-admission and no-later-application proof at the frozen original request cut, complete native request/scope coverage and the protected current-plan/retirement-fence compare. Retain its final unadmitted scope fence at the same admission boundary so no prepared, queued, deferred or alias request can later apply. Missing reservation/instance, expired/pruned detail, lost receipt or uncertain application supplies neither proof and never releases M70/M31 custody. Preserve the producer's optional-deadline/untimed intent; this timed receiving route names missing route/deadline as pending, never fabricates a clock, duration, renewal or final no-application result.
