---
id: Evidence-M66-T32-fix-checks
title: "Original judgement duty and uncertainty-class bounded checks"
type: value_object
object: value_object
---
# Original judgement duty and uncertainty-class bounded checks

Focused SWM-1547 source evidence for approved M66 design SR-635 and M31 cause-class ruling SR-636. This covers only the new rules and their fix diff. Earlier M47/M06/owner-join checks and original review records remain intact; this evidence grants no production or global acceptance.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Original judgement request

[M66-judgement-request](../contracts/M66-judgement-request.md) binds permanent intervention/application/window/clock/purpose identity separately from mutable sample/revision fences. E488's two T17 self-loops capture one local intent through M55; they grant no duty deadline or E274. The explicit local T17 issue continuation qualifies current independent authority, complete M68 tuple/policy and expected revision before once-only issuance. Its Applied/Measuring bindings add no new From/To pair. T19 original-judgement-read is an exact recorded-fact no-effect recovery, including after terminal judgement; it cannot upgrade missing terms or resend.

[Evidence-M66-judgement-request.fsl](Evidence-M66-judgement-request.fsl) retains two interventions, two original application/window causes, Applied/Measuring/Terminal, mutable sample revisions, unissued/pending/admitted/settled/never-sent intent phases, original cause/journal/key/request, immutable deadline and send count. A finite M68 receiver has two original-key slots with separate instance, assignment, submission, independent acceptance and settlement. Admission and assignment counts derive from those actual slots; E274 comes only from their assignment. The independently read key-index instance and actual duty instance must agree.

Eight positive histories cover both interventions/causes/source states, once-only capture/request/admission/assignment, exact lost-reply readback, known versus unknown original index, terminal/issuance races in both orders, no terminal late creation and accepted/settled original completion. Six missing-policy/clock/purpose/profile/grant/scope cases stay unissued. Later valid policy upgrades an unissued intent exactly once, while post-issue deadline changes cannot mutate it. Foreign intervention and seven individual owner/key/request/application/window/deadline/instance substitutions cannot bind or settle the original. Assignment/submission without independent acceptance/custody is not settlement.

| Function | Expected and observed | Concrete forbidden mutant history |
|---|---|---|
| checkAll | true | Original producer/receiver/custody histories and adverse bindings above |
| negativeMutableRevisionKey | false | Same original window is replayed after sample revision changes; mutable-key mutant admits a second slot/duty |
| negativeForeignRoleAdmission | false | B's genuine original admission satisfies A by a role-only mutant; A's pending/no-binding oracle fails |
| negativeWindowDeadline | false | Missing judgement policy is replaced with measurement window end; a duty is admitted instead of local pending |
| negativeLocalE274 | false | M66 emits assignment before M68 assigns; zero-local-E274 oracle fails |
| negativeLostReplyResend | false | Original request was admitted but response/index is unreadable; absence mutant sends a second command |

The two-slot bound limits this witness, not production capacity. Policy deadline is normalized to original instant3, with an illegal replacement9 and measurement-window fallback2 in the mutant. Native readbacks, original M55 journal, genuine policy/grant/profile/clock authority, independent M68 result/custody and serialized comparisons are enabling assumptions. No peer inner codec or deployed receiver is proved.

## T32 cause class and original divergence publication

[M31 original divergence observation](../machines/protected-effect/m31_original_divergence_observation.md) defines the existing protected Board/Runtime FR-019 writer's exact expected/observed original case/intent/attempt/provider/obligation comparison and stable occurrence/outbox. It preserves all supported types and separates recording from enforcement qualification. Unknown is no confirmed discrepancy, while complete authoritative absence can prove a required-evidence contradiction. The 36 ordinary T32 bindings retain all source actors/events/guards/reconciliation/custody/readback/no-second-call behavior with empty unconditional emissions. T18/T20 known-conflict paths remain unchanged.

[Evidence-M31-T32-classes.fsl](Evidence-M31-T32-classes.fsl) contains every actual typed row, source state, event and principal: six custody states times E384 dispatcher/launcher/operator, E149 Runtime authority and E162 native-harness/Runtime. Each case runs with zero or one prior provider call. Unreadable outcome still reconciles once, preserves original key/intent/attempt/generation, makes zero fresh calls and emits no E211. This includes legitimate earlier authorized effects followed by a fence, not retroactive authority divergence. T08 false/unknown-authority and known/unknown no-claim sibling cases retain local refusal or possible custody without divergence.

Authenticated exact expected/observed provider effect without its recorded move and complete required-receipt absence produce one original Board/Runtime E211 with effect and evidence types. False, unreadable, wrong-cut or unauthenticated proof cannot publish. Exact replay retains original occurrence/outbox and custody. One observation count is bounded to original plus one possible mutant republication; no provider retry is authorized.

| Function | Expected and observed | Concrete forbidden mutant history |
|---|---|---|
| checkAll | true |72 source-cause/prior-call histories, independent positive/unknown publication, original replay and T08 sibling controls |
| negativePossibleDispatchDivergence | false | A possibly spent legitimate call with unreadable outcome is mislabeled confirmed divergence |
| negativeDropOriginalKey | false | Cancellation/fence/interruption discards the original contention key |
| negativeRetryOnCancellation | false | Cancellation adds a provider call instead of preserving the original attempt |
| negativeSuppressConfirmed | false | A blanket E211 ban suppresses the separately confirmed positive |
| negativeRepublishObservation | false | Replaying one qualified observation creates a second occurrence |

Both models pass final native checks, and all twelve final interpreter requests complete with exit0 and empty diagnostics: two positive suites true and ten meaningful mutants false. False is the expected concrete disagreement with the safety oracle, not a native refusal. During authoring reserved identifiers and one native lowering issue were corrected; the changed M66 binding controls were checked again. Exact commands, raw exits, original source provenance and logs are retained externally under reports/AIDLC-2026-12-31/board1547/author. Earlier passing models were not rerun. These finite checks assume truthful authenticated owner records and protected ordering; they prove no installed storage/network/provider behavior, arbitrary-history liveness or human acceptance.
