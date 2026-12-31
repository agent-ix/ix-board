---
id: Evidence-M47-review-entry-checks
title: "Current merge evidence and successful review-entry bounded checks"
type: value_object
object: value_object
---
# Current merge evidence and successful review-entry bounded checks

Focused author evidence for the SWM-1547 mixed/bug SPEC Block on merged Board base `368528085dcac9ad2d89e2699da50f972a249041`. The accepted design received independent PASS in Linear comment `8f44994a-2b2f-475e-ae25-563410f77cc2`. This evidence does not accept the full M01–M76 register or qualify an installed implementation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Normative boundary

[M47-MergeGuardEvidence](../machines/merge/M47-MergeGuardEvidence.md) is the one guard-cut definition. It derives complete required method membership independently from policy/M70 plan and identifies original accepted evidence and attributable owner revisions/fences. [M47-ConditionalMergeEffect](../machines/merge/M47-ConditionalMergeEffect.md) resolves the exact E199 owner decision/cut; [M31 protected operating records](../machines/protected-effect/machine_m31.md) specify the existing admission, authorization, claim and spend-reference joins. No public payload field, direct owner subscription or parallel authorization is added. Unsupported currentness-fence interfaces are unknown and held.

[M06 G06-tests](../machines/change/machine.md) defines one successful-original-result qualification for T13 and T23. It requires exact original M36 results and policy-required outputs, while M35 continues recording terminal facts. T24 preserves unchanged-head facts and awards no new success credit. D-009 expiry, D-010 single/group base policy, conditional provider head matching and original uncertain custody remain in their existing source rules.

## Stateful two-cut model

[Evidence-M47-current-cut.fsl](Evidence-M47-current-cut.fsl), SHA-256 `9ff612120859c81445be669578223ff71609fe0acf2edcff81aa3b35985c0dc9`, retains an original candidate, intent, reservation, attempt, conditional argument identity, E198 authorization cut, E199 admission cut and durable spent cut. Transitions run Candidate→Authorized→Reserved→Admitted→Claimed, or Held, with lost reply retaining Uncertain custody. Observation coordinates are bounded 0–2, source revisions 1–2 and calls 0–2. Methods A/B are required at cut 0; an independent policy change can require C while submitted passes still cover only A/B.

Twelve independent current-source changes are exercised before admission and after admission/read but before claim: B acceptance withdrawn; blocking finding reopened; applicable qualification Failed; reviewer-use grant revoked; tested tree stale; owner unreadable; required membership adds C; method definition changes; policy unknown; policy revision changes while every predicate still qualifies; currentness fence unsupported; or foreign subject. Each history checks a named Held disposition, zero calls and retained original custody. The qualified revision-only change fails the protected comparison, so a fresh Boolean alone cannot satisfy this suite.

The unchanged complete observation admits exactly one call with original and spent cut identities retained. Duplicate admission/claim and lost-reply replay after later withdrawal preserve original intent/reservation/attempt/arguments/spend receipt and at most one call. Invalidation winning before claim denies it; claim winning before later withdrawal retains original uncertain custody. Revocation does not undo a completed call.

| Request function | Expected and observed | Concrete control |
|---|---|---|
| checkAll | true | 24 denial histories, unchanged exactly-one call, both claim/invalidation orders and original replay |
| negativeStaleSnapshot | false | Authorize at cut 0, withdraw B at cut 1; the mutant reuses stored authorization/admission and makes one call, violating the same zero-call oracle |
| negativeSubmittedMembership | false | Policy requires A/B/C, passes cover A/B; the mutant infers requirements from passes and calls, violating the incomplete-set zero-call oracle |
| negativeReplaySecondCall | false | A call loses its reply; the mutant spends again under later withdrawal, reaching two calls and violating the same at-most-one oracle |

Assumptions are truthful authenticated exact owner readbacks, changes advancing qualified source revisions/fences, and serialization of relevant invalidation with the protected compare-and-claim. These remain production qualification obligations. Normalized strings represent original identities, not peer codecs. The model proves these finite safety traces, not durable storage, network authentication, distributed transactions, arbitrary histories or liveness.

## Review-entry outcome model

[review-entry-tests.fsl](../machines/change/review-entry-tests.fsl), SHA-256 `252e5b020ac2441b9ef5505996ac7b6c91c2d901984db22536d8ff23fb4b6363`, applies one predicate to T13 and T23. Its 13 cases per route are exact success; failure; cancellation with exit zero; unknown outcome; wrong original request, source, operation, placement or attempt; wrong head or environment; missing required output; and missing receipt. Only exact success earns new success credit. Exact failed/cancelled receipts remain terminal facts, preserving M35 ownership.

An independently known policy requiring no tests permits the empty set. Missing policy holds even with a success receipt. Thirteen T24 controls award zero new success credit and require unchanged head and terminal findings; changed head and nonterminal findings deny. M47 still qualifies current tests independently. The model has one required test/output; all-member quantification remains the normative rule.

| Request function | Expected and observed | Concrete control |
|---|---|---|
| checkAll | true | 26 outcome cases, two known-empty and two unknown-policy controls, 13 same-head/no-new-credit controls plus changed-head/nonterminal denials |
| negativeReceiptOnly | false | Receipt-only mutant admits a cancelled exit-zero original run at both T13 and T23, violating the same no-entry oracle |

## Native execution and source scope

The existing native FSL binary passes both final checks at S4 with empty diagnostics. All six interpreter requests complete at S6a, exit 0, diagnostics empty: two positive suites true, four weakened-rule controls false. False is a concrete disagreement with the safety oracle, not native refusal or a failed final test. Initial checks rejected reserved identifiers; these were corrected before execution. Only the changed M47 check repeated after adding the revision-only race and unsupported-fence controls.

Commands are `fsl check --format json <model>` and `fsl run --engine interpreter --format json <request>` using the installed binary. Exact commands/logs, source hashes, changed-join register and validation receipts remain outside the repository under `reports/AIDLC-2026-12-31/board1547/author/`. No Cargo, Docker, runtime change, dependency pin move, old unrelated model or aggregate gate is part of this block. Original tracked and untracked reviews remain preserved and excluded.
