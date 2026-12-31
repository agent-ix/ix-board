---
id: Evidence-M68-m70-scope-checks
title: "M68 original M70 agreement-method duty checks"
type: value_object
object: value_object
---
# M68 original M70 agreement-method duty checks

Focused author evidence for the M70→M68 agreed-method join on Board base9674c27e25d87c8d7c8d12bd6bc902edf5114299. This is specification/model validation, not implementation conformance, producer publication or independent acceptance.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Actual source and local definition

Shared FR1546 at147d889bc17669bcd0666ad73628d68a374fbe42 assigns E281 to Quoin with assessment_plan and acceptance. Bounded primary REST reads at actual Quoin main ea33d1ec5fd5a3c501c394318bf9d37fa0190c2a cover E281, M70AssessmentPlan, M70EvidenceDutyHandoff, scoped-readback and M70 T06. The existing handoff freezes the original method set, commits a request per method and requires current-plan/no-retirement compare; it still names the missing applicable M68 route. The matching new producer adapter/outbox codec is not claimed published.

[M68-m70-method-scope](../contracts/M68-m70-method-scope.md) declares the normalized original plan/agreement/method/member capture and sole durable scope key. Request aliases, requester, deadline, subject additions and wrapper/event identity never widen that key. Both original request and scope indexes participate in the same protected admission. Scope reservations survive terminal settlement and pruned/expired detail. A native minimal marker returns original admission references without reconstructing missing payload or proving full settlement.

[M68-m70-scope-readback](../contracts/M68-m70-scope-readback.md) distinguishes pending/unknown no-instance from final no-admission. Finality requires BOTH no-admission and no-later-application proof at the exact frozen request cut, complete indexes and a protected plan/retirement compare. Its native unadmitted-scope fence is persisted under the SAME admission-reservation boundary and checked by prepared/queued/alternate-key commits. Admission that won first precludes a no-admission verdict; fence that won first excludes later alias application. Empty lookup, current-parent snapshot, deadline absence, expiry or source uncertainty supplies no finality.

Actual source/duty/task definition selects the governing scope profile; no caller generic downgrade is possible. Thirty-two selected existing typed clauses add governing-definition presence/profile qualification and conditional required M70 capture/member/reservation proof. Existing admitted-duty bindings also retain that original scope through one_shot_admission_current/duty_binding_current. E281 grants no M68 action/assignment/acceptance/waiver; open role/task/case and real native grant/issuer/custody proofs remain conjunctive. Historical readback after parent retirement uses original pins and current native handling, without renewing workflow authority. E274/E276, no-recurrence and original clock retirement remain with their actual owners.

## Bounded native model

[Evidence-M68-m70-scope.fsl](Evidence-M68-m70-scope.fsl) uses two storage slots to bound these cases, not to limit production capacity. It models two original required method definitions/revisions, two actual agreement revisions, exact original E281/outbox/subject coordinates, ordinary request identity versus agreement-method scope identity, current native/requester/grant/role/task/case/profile/source-plan/fence/index/deadline proofs, original independent acceptance/custody and retained scope markers.

The owner-provided original agreement and approved method set are enabling assumptions independently tested through field, issuer and proof mutations. Concrete strings normalize issuer-qualified references, not a new peer wire format. Exact record/member applicability and real source codec/native storage qualification remain outside this finite model.

checkAll covers original admission/replay, both alias race orders, one duty for each required method, changed same-key terms, original-versus-latest membership, different actual agreement scope without old override, independent settlement, pruned/expired detail retention, original receipt read after grant/parent retirement, final unadmitted marker, both retirement/admission race orders, uncertain/no-later proof refusal, ten fresh-authority failures and seven retirement-proof failures. No old graph, one-shot, journal or clock model is rerun.

## Original publication interpreter outcomes

Native fsl check succeeds with diagnostics empty. Thirteen declarative requests execute with the interpreter only, all exit0/completed/diagnostics empty. checkAll returns true. Each of twelve explicit weakened controls returns false:

| Function | Mutant detected |
|---|---|
| negativeAliasScope | Comparing only request key lets a different key create another duty in the same agreed-method scope |
| negativeLatestMembership | Using a later registry method instead of the original agreed set |
| negativeOuterEventScope | A changed E281 wrapper/publication identity bypasses the original agreement/outbox join |
| negativeGenericDowngrade | Caller generic profile choice bypasses required M70 scope |
| negativeForgetTerminalScope | Pruning forgets occupied scope and permits another alias duty |
| negativeRenewHistoricalGrant | Requiring a renewed workflow grant for original native readback |
| negativeMissingNoLater | Current absence alone is treated as final no-application |
| negativeForeignIssuer | Matching coordinates without authentic original issuer |
| negativeWrongFrozenCut | No-admission/no-later proofs from another request cut |
| negativeE281GrantOnly | E281 approval alone supplies M68 action authority |
| negativeForeignSettlement | Another required method under the same request key settles this duty |
| negativeLateAliasAfterFinal | A prepared alias commits after the final native scope fence by checking only its request key |

False is the expected concrete disagreement between a weaker mutant and the actual predicate/result, not a failed native execution. Requests/results and .check.result.json are retained beside the model.

## Structural scope

Published native Quire0.62.1 and the five explicit module roots validate and semantically extract only changed/new Markdown. Existing registry warnings remain separate. M68 operating transitions, states, actors, clocks, terminal inventory and From/To table are unchanged; only necessary scope fields/guard evidence and32 clause conjuncts are added. No M55/M57/common EVIDENCE-* change, new numbered event, fake peer producer, arbitrary actor or physical owner codec is introduced. Missing producer/codec/current authority/deadline evidence safely blocks the affected interpretation; it does not create a default deadline, renewal, waiver or blanket SPEC freeze.

## Main reconciliation and original producer readback

Reconciliation against Board133853ba5ae17aa731bae63e4eb05ceb53c0ac95 examines all five overlapping M68 paths: machine, effects, duty, disposition and local input. It preserves T34's protected M70 current-plan/retirement admission fence, T35's pre-creation no-admission read, validated optional supplied admission and original recorded refusal. The release source/projection and guards introduced by #459/#460 remain intact. The pre-creation M68-one-shot-absence and frozen-cut M68-m70-scope-readback carriers use the single final_nonadmission verdict. Both require the same original agreement/member scope, complete request-key/method-scope indexes and joint no-admission/no-later-application fence at the frozen original cut. Pending/unknown and absent_at_cut remain unresolved for retirement; a separately observed later fence cannot promote them.

Read-only primary Quoin source at5f88c1d0 confirms E281's independent reviewer act, M70AssessmentPlan's original complete method set and M70EvidenceDutyHandoff's request per original method and protected current-plan/fence join. That source now publishes the timed adapter to Board133853ba and requires final_nonadmission; its optional-deadline-absent intent remains untimed, unsent and unregistered. This reconciliation adds no producer fields, codec or automatic grant and does not claim that source already implements the new agreement-qualified receiver reservation.

checkRetirementAliasRace explicitly prepares alternate-key authority before retirement and checks both serialized commit orders. A winning final scope fence blocks the delayed alias and original admission, including after a lost retirement reply. Exact original replay returns that stored final verdict rather than treating its own retained marker as a new conflict. A winning alias admission prevents no-admission; its original reference remains readable without renewing the workflow grant. The existing negativeLateAliasAfterFinal control rejects a commit that checks only the alias key. The revised scope model check and13 interpreter requests exit0/diagnostics empty: checkAll true,12 adverse controls false. SHA256 3d3a8a8090879a8f2b1c168f174e29b25c4e73ac9700c61b71f89b4667b77306.

The affected assessment-readback model now checks both final carriers, nonfinal/unknown results, frozen-cut/dual-index/no-later requirements, optional supplied admission validation and original refusals. Its positive request returns true and two new weakened controls return false. SHA256 cbdefa01e7160ace406f413f5975e855f3b046fe73d0c11dbff7ec0e14caecdf. The unchanged one-shot model's12 affected requests also pass (one true,11 adverse controls false). Combined with M57, four model checks and45 interpreter requests complete: four true suites and41 false adverse controls, all exit0 with empty diagnostics. Complete logs reside in /Users/peter/dev/reports/AIDLC-2026-12-31/board461; new request/results remain beside the models. These are bounded source checks, not implementation, producer-reservation conformance or independent acceptance.
