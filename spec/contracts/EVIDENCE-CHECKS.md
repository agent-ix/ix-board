---
id: EVIDENCE-CHECKS
title: "Evidence and measurement design checks"
type: value_object
object: value_object
---
# Evidence and measurement design checks

New SPEC only, 30 December 2026. Worktree factory-evidence-spec. Authored machine IDs M50–M57, M63, M64, M66, M68; tickets SWM-1560–1566, SWM-1616, SWM-1619, SWM-1618, SWM-1621, SWM-1623. No old ticket, PR, fixture, implementation source, build or install was changed. Root owns approved publication, tracker records and independent review.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Actual checks

| Check | Actual result | Boundary |
|---|---|---|
| quire validate --scope . spec/machines/M*.md | All 12 pass; carried-unchecked OCL warning for RevisionMatches | Structure, vocabulary/operation references and normalized model shape; operational guard truth is not proved |
| quire validate --scope . spec/contracts/EVIDENCE-OPERATIONS.md | Pass | Value-object structure |
| quire validate --scope . spec/contracts/EVIDENCE-EVENTS.md spec/contracts/events/E*.md | Exit 3; all 66 event declarations fail the installed event record schema | Proper Timestamp occurrence retained; installed extractor emits KernelScalar target object while OccurrenceTypeRef expects bare Timestamp. Shared publication/tool compatibility issue, not weakened locally |
| quoin validate --repo . --json | findings: [] | Deterministic repository QA gate assessment only; this is not independent design review |
| fsl check spec/formal/M52-protected-capacity.fsl --format json | success S4, no diagnostics | Native model admission |
| fsl check spec/formal/M55-replay-identity.fsl --format json | success S4, no diagnostics | Native model admission |
| fsl check spec/formal/Evidence-structural-graphs.fsl --format json | success S4, no diagnostics | Native model admission |
| fsl run spec/formal/M52-protected-capacity.run.json --engine interpreter --format json | completed boolean true | Protected-capacity predicate comparison within stated finite bounds |
| fsl run spec/formal/M52-protected-capacity.negative.json --engine interpreter --format json | completed boolean false | Deliberately omitting protected reserve admits a background request at the operator floor; expected counterexample detected |
| fsl run spec/formal/M55-replay-identity.run.json --engine interpreter --format json | completed boolean true | Original event identity, original eligibility cut, duplicate/conflict preservation and interrupted projection recovery |
| fsl run spec/formal/M55-replay-identity.negative.json --engine interpreter --format json | completed boolean false | Deliberately applying one event's move twice violates at-most-one accepted move |
| fsl run spec/formal/Evidence-structural-graphs.run.json --engine interpreter --format json | completed boolean true | All declared states have finite path witnesses and every nonterminal has a non-self exit |
| fsl run spec/formal/Evidence-structural-graphs.negative.json --engine interpreter --format json | completed boolean false | A Requested-to-Fresh shortcut is absent; expected negative witness detected |

Native binary used directly, without compile/build/install: /Users/peter/.ix/ix-build/targets/petertitanfilament-driver-e95f099711af2426-160f72160c7129ae/release/fsl. Each result JSON is beside its declarative request under spec/formal/. The CLI returns exit 0 for a completed Boolean computation even when its value is false; the Boolean, not exit 0, is the stated oracle.

Checked formal source SHA-256 values:

| Source | SHA-256 |
|---|---|
| Evidence-structural-graphs.fsl | 099fa9ea76a38b22d8b2d8507629cc5ddafbb91d3f39b23be1160ad9a3e55ed6 |
| M52-protected-capacity.fsl | 76c3268e3f3af59a21e1f4ae24416dd10f9baa97ae649b4818bf17f336b9146c |
| M55-replay-identity.fsl | dab1bd812955f799f5d2d69628a9bfd0d75b2d618ac55e25971b65cb20db4441 |

## Formal assumptions and bounds

M52 enumerates remaining 0–4, outstanding reservations 0–2, common/protected reserves 0–1, request cost 1–2, and all operator/known/backoff/approved Booleans: 1,920 combinations. The model checks post-reservation common headroom, protected background headroom, fail-closed policy/evidence/backoff and non-vacuous grants, plus a two-dimension conjunction with one failing dimension. Units are abstract and do not approve 250/500/60 s or prove cross-host atomic store behavior. It assumes the caller class and provider/reset evidence were authenticated and reservation counts are exact. Serialization/CAS implementation equivalence remains future evidence.

M55 enumerates two payload observations from 0–2, both eligibility values and both interruption choices: 36 combinations. One identity slot stands for one immutable producer event/move key; identity separation is an assumption, not an unbounded journal proof. A first append captures eligibility at its original cut; conflicting content cannot replace that first payload; exact replay cannot change eligibility or accept a second move; interrupted append-before-projection resumes the missing move rather than advancing a duplicate-only cursor. Native pure interpretation produces no live effects. The model does not prove the real decoder, route computation, arbitrary event reordering, multi-host transaction implementation or live reducer equivalence.

Graph witnesses are generated from the exact typed From/To projection of the authored rows, with each operation retaining its detailed guard/event/actor/effects. They check structural reachability and a non-self continuation under enabling-guard assumptions, not guarded liveness or successful external service behavior. They cover 112 states; longest path is bounded by the finite declared graph. A pending owner approval may make a structurally reachable state unavailable at runtime. M57 uses explicit same-commit schedule projections for success/failure, preserving distinct schedule/run records.

## State witnesses

| Machine | States | Decision rows | Typed edges | Paths from initial (state sequence) | Nonterminal exit check |
|---|---|---|---|---|---|
| M50 | 17 | 34 | 54 | Requested; Requested → Failed; Requested → CacheLookup; Requested → Deferred; Requested → CacheLookup → FreshHit; Requested → CacheLookup → Miss; Requested → CacheLookup → Expired; Requested → CacheLookup → Invalidated; Requested → CacheLookup → Miss → Admission; Requested → CacheLookup → Miss → Admission → Admitted; Requested → CacheLookup → Miss → Admission → Held; Requested → CacheLookup → Miss → Admission → Admitted → Fetching; Requested → CacheLookup → Miss → Admission → Admitted → TimedOut; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Incomplete; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating → Publishing; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating → Publishing → Fresh | Every nonterminal has a declared non-self edge; interpreter true |
| M51 | 10 | 24 | 67 | Absent; Absent → RefreshClaimed; Absent → RefreshClaimed → Refreshing; Absent → RefreshClaimed → Expired; Absent → RefreshClaimed → Refreshing → Published; Absent → RefreshClaimed → Refreshing → Superseded; Absent → RefreshClaimed → Refreshing → Unavailable; Absent → RefreshClaimed → Refreshing → Published → Fresh; Absent → RefreshClaimed → Dirty; Absent → RefreshClaimed → Dirty → Verifying | Every nonterminal has a declared non-self edge; interpreter true |
| M52 | 8 | 19 | 61 | NoEvidence; NoEvidence → FallbackActive; NoEvidence → FreshServerEvidence; NoEvidence → FallbackActive → EvidenceInvalid; NoEvidence → FreshServerEvidence → BackgroundHeld; NoEvidence → FreshServerEvidence → ServerReserveHeld; NoEvidence → FreshServerEvidence → ExpiredEvidence; NoEvidence → ServerBackoff | Every nonterminal has a declared non-self edge; interpreter true |
| M53 | 9 | 18 | 22 | Proposed; Proposed → Reserved; Proposed → Refused; Proposed → Deferred; Proposed → Reserved → Dispatched; Proposed → Reserved → Expired; Proposed → Reserved → Dispatched → Answered; Proposed → Reserved → Dispatched → Uncertain; Proposed → Reserved → Dispatched → Answered → Settled | Every nonterminal has a declared non-self edge; interpreter true |
| M54 | 9 | 21 | 45 | Uninitialized; Uninitialized → Bootstrapping; Uninitialized → Bootstrapping → Validating; Uninitialized → Bootstrapping → Partial; Uninitialized → Bootstrapping → Interrupted; Uninitialized → Bootstrapping → Partial → Reading; Uninitialized → Bootstrapping → Validating → Committed; Uninitialized → Bootstrapping → Validating → Repairing; Uninitialized → Bootstrapping → Partial → Invalidated | Every nonterminal has a declared non-self edge; interpreter true |
| M55 | 12 | 26 | 46 | Open; Open → Reading; Open → Reading → Validating; Open → Reading → Gap; Open → Reading → Validating → Deduplicating; Open → Reading → Validating → Conflict; Open → Reading → Validating → Deduplicating → Appending; Open → Reading → Validating → Deduplicating → Current; Open → Reading → Validating → Deduplicating → Appending → Folding; Open → Reading → Gap → Resuming; Open → Replaying; Open → Replaying → Stopped | Every nonterminal has a declared non-self edge; interpreter true |
| M56 | 8 | 16 | 29 | Open; Open → Collecting; Open → Collecting → Sealed; Open → Collecting → Sealed → Evaluated; Open → Collecting → Sealed → Evaluated → Returned; Open → Collecting → Sealed → Evaluated → Returned → Published; Open → Collecting → Sealed → Evaluated → Returned → OlderThanCurrent; Open → Failed | Every nonterminal has a declared non-self edge; interpreter true |
| M57 | 10 | 31 | 74 | Scheduled; Scheduled → Due; Scheduled → Due → Claimed; Scheduled → Due → Deferred; Scheduled → Due → Overdue; Scheduled → Due → Claimed → Running; Scheduled → Due → Claimed → Running → Failed; Scheduled → Disabled; Scheduled → Due → Claimed → Running → Succeeded; Scheduled → Due → Claimed → Running → Succeeded → NotDue | Every nonterminal has a declared non-self edge; interpreter true |
| M63 | 4 | 18 | 31 | Issued; Issued → PartlyMatured; Issued → Matured; Issued → Voided | Every nonterminal has a declared non-self edge; interpreter true |
| M64 | 8 | 26 | 54 | Scheduled; Scheduled → Collecting; Scheduled → Collecting → Complete; Scheduled → Collecting → Partial; Scheduled → Collecting → Failed; Scheduled → Collecting → Complete → Publishing; Scheduled → Collecting → Complete → Publishing → Published; Scheduled → Collecting → Complete → Publishing → Published → Expired | Every nonterminal has a declared non-self edge; interpreter true |
| M66 | 7 | 23 | 38 | Proposed; Proposed → Applied; Proposed → Withdrawn; Proposed → Applied → Measuring; Proposed → Applied → Measuring → Helped; Proposed → Applied → Measuring → DidNotHelp; Proposed → Applied → Measuring → Inconclusive | Every nonterminal has a declared non-self edge; interpreter true |
| M68 | 10 | 33 | 75 | Scheduled; Scheduled → Due; Scheduled → Due → Assigned; Scheduled → Due → Assigned → InProgress; Scheduled → Due → Assigned → InProgress → Waiting; Scheduled → Due → Assigned → InProgress → Submitted; Scheduled → Due → Assigned → InProgress → Submitted → Accepted; Scheduled → Due → Assigned → InProgress → Submitted → Accepted → Closed; Scheduled → Due → Overdue; Scheduled → Waived | Every nonterminal has a declared non-self edge; interpreter true |

## Source dispositions and closures

The machine Existing code sections preserve T3 §9.3 and the source-audit keep/change/remove mapping for each owned family. The audit identifies no implemented transition list for these evidence/measurement parts, so this report does not invent row-level implementation coverage. Each new operation preserves its Mnn-Tnn identifier for later generated conformance checks. No deletion-by-filename is authorized; T3's roughly 150 old Board files are outside this new-SPEC batch.

D079 remains source-limited: FR-088's typed before/after handoff is not evidence of adoption, so unqualified semantics stay E001. D080 resolves batch/lane/stage dispatch to E217, with no child reservation inference. D081 resolves identified measured improvement evidence to E269, with ordinary round evidence otherwise inert and no M07 authority. D085 uses M32; D086 keeps protected effects at M31. D087 latest-only and D088 observatory removal/D089 Board declarations are applied. D099 automatic forecast issue/D100 partial cancellation, D101 decision-series records, D106 design-first proposals, D109 pass-backed wake and D111 fixed offset are applied.

## Remaining blockers and review handoff

| Dependency | Affected rows | Safe behavior and recommendation |
|---|---|---|
| Approved FR-020 publication/revision | Any row authorizing a live effect | Keep blocked until exact approved contract revision is bound; reviewed draft is not approval |
| Shared event-catalogue codec agreement, SWM-1546 | All 65 per-kind event declarations | Exact producer/consumer/subject/coordinates and logical field aliases are recorded per artifact; expanded local payload fields must receive an approved owner codec/version binding before live use |
| Published machine extension, SWM-1545 | All interim state_machine artifacts | Preserve row IDs and detailed semantics for conversion; existing type allows one emitted declaration only, so typed Emits is empty and complete emission lists stay on operations |
| OWNER D082/D083 | M52 admission; M53 shared-credential reservation | No policy guesses, no local operator bypass; obtain approved credential scope/reserves/horizon and atomic custody authority |
| Provider adapter qualification D084 | M54 authoritative interval/absence | Keep gaps visible; require targeted positive read or qualified deletion/filter-exit semantics |
| OWNER/series owner D102 | M64 current decision-readable series | Require explicit freshness policy; historical display cannot become current |
| OWNER/measure owner D105 | M66 application, window and verdict | Require explicit minimum coverage and window; otherwise no application or helped/did-not-help claim |
| OWNER D110 | M68 wake/triage missed policy/lapse | Pending policy is not an approved lapse default; no automatic lapse/carry instantiation |
| Exact operation variants and service job bounds | M50 G50.1, M57 declaration | T1's ~60 grouped source families/command ceilings are authored; exact alias/cadence-child expansion and absent job bound values require owner declarations before enabling |
| Event Timestamp schema compatibility | EVIDENCE-EVENTS Quire validation | Retain correct event payload declaration and error evidence; shared module fix/publication is root-coordinated |
| Independent design review | Entire batch | Root will dispatch a reviewer and record findings/dispositions on Linear; no self-approval claimed |

## Findings resolved during authoring

1. A duplicate-only M55 batch could skip a missing projection after interruption. T24 now requires accepted-move/projection receipts before cursor advancement.
2. M53's source draft would let operator requests bypass an undecided shared-credential reservation. T05/T17 now defer all affected callers pending D082.
3. M52's draft described 60 s as a starting horizon. It is now explicitly approval-gated alongside reserves.
4. M57's combined run/schedule targets omitted Succeeded from the first typed projection. T30/T31 now name the same-commit schedule projection explicitly, and the exact corrected graph passes all witnesses.
5. KB business definitions/duty lists were normative in the inputs. Normative ownership now resides in these repo artifacts, and the Board register excludes other service-owner declarations and ix-observatory.

## Did I fully develop this?

The 12 assigned machine drafts, 65 individual typed event targets plus payload/operation registry contracts, and three bounded native models are authored and checked to the installed tools' supported extent. The explicit publication, policy, provider and independent-review dependencies above prevent an approval/implementation-ready claim. No build, installation, source implementation, tracker mutation, commit or push was performed.
