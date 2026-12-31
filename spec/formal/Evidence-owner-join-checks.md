---
id: Evidence-owner-join-checks
title: "Original advisory, handoff and refusal owner-join checks"
type: value_object
object: value_object
---
# Original advisory, handoff and refusal owner-join checks

Focused source evidence for SR-626's three SWM-1547 design findings, posted in Linear comment569bf9db. This supplements the [M47/M06 current-cut evidence](Evidence-M47-review-entry-checks.md); it is not a full-register acceptance, runtime implementation or installed owner qualification.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Source rulings

SR-626 FND-001: [E500](../events/E500.md) and [M01-IntakeClassification](../machines/work-intake/M01-IntakeClassification.md) define the authenticated Planner/tooling-lead classification and M01 controller's original advisory record/E500 outbox. Exact original E010/request/revision, ordered search source/coverage revisions and classifier authority qualify current evidence. Replay retains the original; conflict refuses. All four values have no action credit. M01 declares its outside-selector emission without an E500 consumes edge or new transition. D-112 and M69's Planned entry remain unchanged. The matching dev-team FR-1546 E500 row is a separately reviewed source publication in this same Block; until its exact reviewed publication receipt exists, no cross-owner acceptance is claimed.

SR-626 FND-002: [M12 ExactHandoffOffer](../machines/assignment-ownership-epoch/machine.md) resolves original Relay E105 Acted under FR-067 AC-10/11/13/14, independently of Board M21's original E076/FR-1584 offer and FR-1572 AssignmentIssuanceBasis. The phantom Relay M21 authority is removed. A Board label or transport evidence cannot replace recipient action; direct orders need no E105; successor uptake remains E333/E075. Historical replay grants no new issuance.

SR-626 FND-003: [M31 T08](../machines/protected-effect/machine_m31.md) retains its original local decision and proven-undispatched release, with zero provider calls and no unconditional E211 emission. Unproved no-claim retains custody. Only separately authenticated contradiction through M32 G32-1/G32-2 can publish original divergence. Other qualified E211 bindings remain.

## Finite model and oracles

[Evidence-owner-joins.fsl](Evidence-owner-joins.fsl), SHA-256 `8ce2d5ede079392a2750f332a2d29ec0ea60dacbb83f4524cf352285d1fd91be`, has three explicit record/state abstractions. One original identity is retained per abstraction; advisory counters are bounded 0–2, request revisions 1–2, successor issuance 0–1 and provider/divergence counts 0–1. Strings normalize issuer-qualified original references and do not define peer codecs.

The advisory suite issues each of real/fold/duplicate/cancel for one original request, observing one record/outbox, Proposed unchanged and zero calls. Exact repeats return the original; content conflicts preserve it and refuse. Eight independently varied faults are foreign request, stale request revision, missing original/readback, stale classifier, missing searches, incomplete coverage, stale source and incompatible codec. None creates current evidence or implicit real/acceptance. Existing action requires its independent decision and provider readback.

The offered-transfer suite retains an exact Relay+Board proof without issuance, then requires qualified custody/current proof to issue once. Thirteen faults separately deny a foreign Board offer; missing original Relay record, delivered attempt, explicit acceptance or retained Delivered receipt; mismatched grant, recipient, case/plan/generation or controller; unreadable Relay record; missing Board offer; wrong recipient scope; or missing issuance basis. Board-only accepted labels supply no proof. Exact historical replay after the readback becomes unavailable retains the original receipt and one original issuance; a second issuance is forbidden. A direct order has its own authority/custody/basis predicate without E105.

The T08 suite covers verified revocation and unknown authority with proved no claim: original `grant_fenced`/`authority_unverified`, released reservation, zero provider calls and zero E211. Unknown no-claim preserves custody and emits nothing. Duplicate local decisions retain the original reason. The independent M32 predicate permits authenticated original contradictions and denies mere unavailability, unauthenticated proof or missing original occurrence.

| Function | Expected and observed | Concrete counterexample |
|---|---|---|
| checkAll | true | Four advisory values, 32 fresh-advice failures, 13 offered-transfer failures, original replay/independent action and both T08 authority branches |
| negativeRealAcceptance | false | The mutant turns real into Accepted and a provider call; unchanged-state/zero-call oracle fails |
| negativeAdviceReplay | false | The mutant repeats one advisory identity into two records/outboxes; exactly-one oracle fails |
| negativeBoardSelfAttestation | false | Relay original readback is unavailable but Board's accepted label is trusted; no-qualified-proof oracle fails |
| negativeUnknownDivergence | false | Unknown authority with proved no claim emits E211; zero-divergence oracle fails |

The existing native FSL binary passes final check at S4 with empty diagnostics. All five interpreter requests execute once at S6a, exit0, diagnostics empty: one positive suite true and four mutant controls false. Initial author checks rejected reserved `identity` and an insufficiently bounded counter increment; these were corrected before interpreter execution. False is the intended concrete weakened-rule counterexample, not a native refusal. Exact logs/commands remain outside the repository in `reports/AIDLC-2026-12-31/board1547/author/`.

The enabling assumptions are authenticated exact owner records, retained original outboxes and immutable payload comparison, independent current scope/grant and source/coverage qualification, the real Relay FR-067 protected readback and Board's serializable original issuance/custody records. These finite safety checks establish no deployment, arbitrary-history liveness or provider durability. No Cargo, old model or aggregate gate is required.
