---
id: EVIDENCE-CHECKS
title: "Evidence design fix and qualification record"
type: value_object
object: value_object
---
# Evidence design fix and qualification record

Author fix round for the17 findings in independent reviews SR-001–SR-006 (reviewed draft97146a7d, PR439). Review source documents under reviews/ are unchanged. Root owns independent fix verification, tracker dispositions, integration and approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Finding dispositions

These are author dispositions awaiting independent fix-diff verification, not self-approval.

| Finding | Authored disposition | Exact owning material/check |
|---|---|---|
| SR-001/FND-001 | Removed repository-file digest catalogue entirely | This document; no replacement tracking ledger |
| SR-001/FND-002 | Local clock domain/instance/start/retirement/restart bindings authored; typed clocks reference exact rules | EVIDENCE-CLOCKS; all12 operating_contract.clocks; old-boot negative |
| SR-002/FND-001 | One staged journal protocol: atomic append A, atomic case/disposition B, contiguous cursor C; original evidence cut durable | M55 T08/T09/T11/T12/T13/T14/T24; revised replay model and pre-checkpoint negative |
| SR-002/FND-002 | Success/failure/loss preserve latest Disabled schedule control | M57 T14/T15/T17/T18/T26/T30/T31; disabled completion countercase |
| SR-002/FND-003 | Outcome counts derive from immutable per-item receipt set; exact repeats inert, conflicting item receipt blocks | M63 T03/T04/T17/T19/T20/G63-6/G63-9; three-item duplicate countercase |
| SR-002/FND-004 | Attempt readback pins series/period/sealed revision/cut/target/original age; current slot ordered, historical never refreshes | M64 G64-8/T12–16; E261/E483; old-attempt/current-slot negatives |
| SR-003/FND-001 | Exact163 parsed leaves plus mode/alias/native/cadence join and closed port/cost/scope/ceiling profiles replace deferred enumeration | EVIDENCE-OPERATIONS; source base1d2a687c; private source note not a runtime dependency |
| SR-003/FND-002 | Published typed common_contract now binds FR-020; approved revision remains explicitly pending | All12 operating_contract.common_contract/common_revision; no unsupported depends_on edge |
| SR-004/FND-001 | Generation conflict rejects authoritative requester use; only permitted dated display may survive | M50 T30→Incomplete, M51 T08; stale-generation negative |
| SR-004/FND-002 | Reservation consumed by durable before-send fence; crash/unknown fence stays charged, proven unconsumed only may refund | M53 T06/T07/T15/T16; consumed-fence refund negative |
| SR-004/FND-003 | Entity identity separated from immutable fact/version identity; changed revision is new fact, conflicts quarantine | M54 T02/T18/invariant4; changed-version duplicate negative |
| SR-004/FND-004 | Before/after periods bind application time, exact measure/population, unique samples and complete gap-free eligible windows | M66 T03/T07/T08/G66-5/G66-7; pre-change/gap/time-domain cases |
| SR-004/FND-005 | Recurring declaration ensures unique successor independently of close/lapse/waiver; D110 cannot be bypassed | M68 T18/T22/T23/recurrence contract; waiver/policy countercases |
| SR-005/FND-001 | Only M55 stage A raises E240; other machines request append and consume exact pending receipt before commit | M55 T09/T27; M63/M64/M66 emission/effect/inventory fixes; no recursive receipt append |
| SR-006/FND-001 | Absent/invalid/present cache lookup variants distinguish receipt time from observation metadata | E223 individual/registry/schema; fabricated-absence negative |
| SR-006/FND-002 | Unknown retry omitted and unarmed rather than fabricated | E460 individual/registry/schema; unknown-retry negative |
| SR-006/FND-003 | All65 per-kind events plus12 local controller input events use published uses_envelope edge and same occurrence projection | Published0.12 shape validation; shared actual envelope corpus reference |

## Published type consumption and change evidence

Old consumed business module: installed spec-objects-business0.11.0; its released source tag resolves to8818fadbf6001dd1950cc2aa5703c874a90c3f16. New consumed module: spec-objects-business0.12.0 at published Git e8dc67c2fc852e5a40e6972e90e30474cb48d043 (SWM-1545/PR95), read only at /Users/peter/dev/worktrees/i53-published-machine-types/spec_objects_business. No shared installation/schema change occurred.

Read-only git diff --name-status v0.11.0 e8dc67c2 over the module schemas/manifest/README identified the consumed changes: new MachineOperatingContract, MachineActorBinding, MachineTransitionBinding, MachineGuardBinding, MachineGuardEvidence, MachineClockBinding, StateMachineFrontmatter, MachineGuardMode, MachineRowId and MachineUnknownDisposition; modified StateMachine, Transition, Event, OccurrenceTypeRef, ValueObject, OperationExpression and normalized field/clauses. The release also changes aggregate/domain/entity/graph/population/process/repository/variant types and adds schedule/recurrence/compensation/time types; those new object types are not authored here.

Consumer search: all12 spec/machines/M*.md now use operating_contract plus consumes/raises, unique per-event/actor/source/target operations, named derived-evidence clauses, authorities and clock bindings. All65 original per-kind event artifacts and12 local internal controller inputs use uses_envelope. Subject/effect/authority value objects qualify every binding without granting runtime permission. No implementation code consumes the new schema in this change; no Rust test/build is required or run for these declarative-only edits.

Private source-grounding resolved the local registry authoring gap from unchanged implementation base1d2a687c:163 exact parsed leaves, modes, aliases, native providers, Board job templates, actual source ceilings/ages and quota formulas are now normative registry entries. Existing source values are distinguished from T1 targets and pending owner approval.

## Reproducible structural and extraction checks

Use private published native Quire0.62.1 / engine0.75.0 and **five explicit readonly module roots**, as recorded in /Users/peter/dev/task-notes/i53-build-evidence/VALIDATION-STACK.md: business0.12.0, ISO0.30.0, process0.42.0, enterprise0.9.3, governance0.2.4. No ambient installed module is selected.

Command:
```text
/Users/peter/dev/task-notes/i53-build-evidence/tools/quire-0.62.1/quire validate --strict --module /Users/peter/dev/worktrees/i53-published-machine-types/spec_objects_business --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_artifacts_iso --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_artifacts_process --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_objects_enterprise --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_objects_governance 'spec/machines/M*.md' 'spec/contracts/*.md' 'spec/contracts/events/*.md'
```

Observed strict validation: exit0. The old event Timestamp OccurrenceTypeRef shape failure is cleared with this published module/binary stack. Shared registry diagnostics about unresolved legacy roles/edge types still print; they are retained as module-registry limits and are not suppressed or described as a complete registry. No document finding was returned.

Semantic extraction command shape:
```text
quire extract <same five --module roots> --semantic --repo agent-ix/ix-board=/Users/peter/dev/worktrees/i53-ix-board-evidence-spec --repo agent-ix/dev-team=/Users/peter/dev/worktrees/i53-common-contract-corpus --repo agent-ix/ix-build=/Users/peter/dev/worktrees/i53-ix-build-spec <machine-file>
```

All12 extracts returned exit0 with operating_contract retained and document semantic diagnostics empty. Each binding operation and its target-qualified clause occur in exactly one typed transition row; a uniquely derived resolved_target prevents conditional destinations sharing one guard from both firing. Results at inspection:

| Machine | States | Operating bindings = transition rows | Guard bindings | Clock bindings |
|---|---|---|---|---|
| M68 | 10 | 89 | 89 | 2 |
| M53 | 9 | 23 | 23 | 1 |
| M54 | 9 | 50 | 50 | 0 |
| M55 | 12 | 80 | 80 | 2 |
| M50 | 17 | 54 | 54 | 3 |
| M52 | 8 | 67 | 67 | 3 |
| M66 | 7 | 57 | 57 | 1 |
| M64 | 8 | 146 | 146 | 2 |
| M56 | 8 | 44 | 44 | 1 |
| M51 | 10 | 88 | 88 | 2 |
| M63 | 4 | 46 | 46 | 1 |
| M57 | 10 | 81 | 81 | 5 |

Actual cross-slice build events E163–183/E212–215/E249–256/E403–419/E463–474 now reference ix://agent-ix/ix-build/E### and are sourced from the authored build corpus. Local65 E### remain ix-board. Truly undeclared shared/neighbor event artifacts still use explicitly provisional dev-team/E### references pending SWM-1546 namespace/declarations. Individual extraction is **not** a claim of a complete producer/consumer corpus or an approved common revision. The common source corpus is actual reviewed dev-team2e72f7cbee97e5135a7c0db2da60fccd33b204ea; review pin is not owner approval.

## Focused native formal checks

Existing native binary, interpreter only:
/Users/peter/.ix/ix-build/targets/petertitanfilament-driver-e95f099711af2426-160f72160c7129ae/release/fsl

Only modified models/checks were run for this fix. No compile/build/install/new executable harness was introduced. Native-run JSON requests and results are retained beside the FSL source.

| Model/check | Observed result | Meaning and limits |
|---|---|---|
| M55-replay-identity checkAll |completed Boolean true |36 bounded payload/eligibility/interruption cases with staged append A, atomic move/disposition B, cursor C; original eligibility retained and move accepted once |
| M55 negativeDuplicateMove |false |A mutated duplicate acceptance violates at-most-one move |
| M55 negativeCursorBeforeCheckpoint |false |A mutated early cursor commit violates stage-B checkpoint prerequisite |
| Evidence-review-safety checkAll |true |Bounded generation/authority/fence/version/control/item/attempt/time/population/gap/recurrence/clock/lookup/retry predicates and explicit adverse cases |
| negativeStaleFresh |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeRefundAfterFence |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeMutableEntityDedup |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeDisabledCompletion |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeDuplicateItem |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeOldPublication |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativePreChangeEvidence |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeWaiverStopsRecurrence |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeOldBootExpiry |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeFabricatedAbsent |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeUnknownRetry |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| negativeOldCurrentPublication |false |Deliberate adverse/mutated result is rejected by the corresponding boundary predicate |
| Evidence-structural-graphs checkAll |true |All112 states have explicit finite path witnesses and every nonterminal has a non-self exit in the converted typed projection |
| Graph forbidden Requested→Fresh shortcut |false |No undeclared direct success ingress |
| negativeSharedTargetGuard |false |A mutated shared guard cannot authorize both conditional targets; target-qualified guards are mutually exclusive |

The native CLI exits0 for a completed Boolean even when false; the value is the oracle. Models establish the stated finite predicates only, not arbitrary runtime transaction correctness, provider clock conversion, producer authenticity or implementation equivalence. M55 uses one immutable event/subject slot, payloads0..2, both original eligibility values and both interruption choices. Safety model generations/items0..2, temporal instants0..9 and finite Boolean evidence represent exact boundary cases; they do not choose pending numeric policies. Publication ordering is checked with bounded period/cut0..2. Unknown and stale evidence cannot grant authority.

M52-protected-capacity model/source/request/results are unchanged by the fix; its previous true result and missing-reserve false result are retained without rerunning. It covered1,920 combinations of remaining0..4, outstanding0..2, common/protected reserves0..1, cost1..2 and four Booleans, plus a failing-dimension conjunction. It does not approve250/500/60s or prove cross-host store implementation.

## Structural path scope

The FSL graph projection is derived from the exact converted From/To rows, with event/actor alternatives retained as unique operating rows. It establishes structural reachability under enabling-guard assumptions, not guarded liveness. Pending approvals may make a structurally reachable state unavailable. There are112 states and825 operating bindings; source decision identities remain292 rows. Creation/refusal rows describe the documented initial/virtual creation boundary and cannot allocate a durable subject on refusal.

- M68: Scheduled; Scheduled → Due; Scheduled → Due → Assigned; Scheduled → Due → Assigned → InProgress; Scheduled → Due → Assigned → InProgress → Waiting; Scheduled → Due → Assigned → InProgress → Submitted; Scheduled → Due → Assigned → InProgress → Submitted → Accepted; Scheduled → Due → Assigned → InProgress → Submitted → Accepted → Closed; Scheduled → Due → Overdue; Scheduled → Waived.
- M53: Proposed; Proposed → Reserved; Proposed → Refused; Proposed → Deferred; Proposed → Reserved → Dispatched; Proposed → Reserved → Expired; Proposed → Reserved → Dispatched → Answered; Proposed → Reserved → Dispatched → Uncertain; Proposed → Reserved → Dispatched → Answered → Settled.
- M54: Uninitialized; Uninitialized → Bootstrapping; Uninitialized → Bootstrapping → Validating; Uninitialized → Bootstrapping → Partial; Uninitialized → Bootstrapping → Interrupted; Uninitialized → Bootstrapping → Partial → Reading; Uninitialized → Bootstrapping → Validating → Committed; Uninitialized → Bootstrapping → Validating → Repairing; Uninitialized → Bootstrapping → Partial → Invalidated.
- M55: Open; Open → Reading; Open → Reading → Validating; Open → Reading → Gap; Open → Reading → Validating → Deduplicating; Open → Reading → Validating → Conflict; Open → Reading → Validating → Deduplicating → Appending; Open → Reading → Validating → Deduplicating → Current; Open → Reading → Validating → Deduplicating → Appending → Folding; Open → Reading → Gap → Resuming; Open → Replaying; Open → Replaying → Stopped.
- M50: Requested; Requested → Failed; Requested → CacheLookup; Requested → Deferred; Requested → CacheLookup → FreshHit; Requested → CacheLookup → Miss; Requested → CacheLookup → Expired; Requested → CacheLookup → Invalidated; Requested → CacheLookup → Miss → Admission; Requested → CacheLookup → Miss → Admission → Admitted; Requested → CacheLookup → Miss → Admission → Held; Requested → CacheLookup → Miss → Admission → Admitted → Fetching; Requested → CacheLookup → Miss → Admission → Admitted → TimedOut; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Incomplete; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating → Publishing; Requested → CacheLookup → Miss → Admission → Admitted → Fetching → Validating → Publishing → Fresh.
- M52: NoEvidence; NoEvidence → FallbackActive; NoEvidence → FreshServerEvidence; NoEvidence → FallbackActive → EvidenceInvalid; NoEvidence → FreshServerEvidence → BackgroundHeld; NoEvidence → FreshServerEvidence → ServerReserveHeld; NoEvidence → FreshServerEvidence → ExpiredEvidence; NoEvidence → ServerBackoff.
- M66: Proposed; Proposed → Applied; Proposed → Withdrawn; Proposed → Applied → Measuring; Proposed → Applied → Measuring → Helped; Proposed → Applied → Measuring → DidNotHelp; Proposed → Applied → Measuring → Inconclusive.
- M64: Scheduled; Scheduled → Collecting; Scheduled → Collecting → Complete; Scheduled → Collecting → Partial; Scheduled → Collecting → Failed; Scheduled → Collecting → Complete → Publishing; Scheduled → Collecting → Complete → Publishing → Published; Scheduled → Collecting → Complete → Publishing → Published → Expired.
- M56: Open; Open → Collecting; Open → Collecting → Sealed; Open → Collecting → Sealed → Evaluated; Open → Collecting → Sealed → Evaluated → Returned; Open → Collecting → Sealed → Evaluated → Returned → Published; Open → Collecting → Sealed → Evaluated → Returned → OlderThanCurrent; Open → Failed.
- M51: Absent; Absent → RefreshClaimed; Absent → RefreshClaimed → Refreshing; Absent → RefreshClaimed → Expired; Absent → RefreshClaimed → Refreshing → Published; Absent → RefreshClaimed → Refreshing → Superseded; Absent → RefreshClaimed → Refreshing → Unavailable; Absent → RefreshClaimed → Refreshing → Published → Fresh; Absent → RefreshClaimed → Dirty; Absent → RefreshClaimed → Dirty → Verifying.
- M63: Issued; Issued → PartlyMatured; Issued → Matured; Issued → Voided.
- M57: Scheduled; Scheduled → Due; Scheduled → Due → Claimed; Scheduled → Due → Deferred; Scheduled → Due → Overdue; Scheduled → Due → Claimed → Running; Scheduled → Due → Claimed → Disabled; Scheduled → Due → Claimed → Running → Succeeded; Scheduled → Due → Claimed → Running → Failed; Scheduled → Due → Claimed → Running → Succeeded → NotDue.

## Remaining prerequisites, precisely scoped

- Approved FR-020/model revision: typed common_contract is present, common_revision explicitly marks reviewed draft/pending approval. Presence is not permission to act.
- Shared catalogue codec agreement and actually missing neighbor event declarations: per-kind logical aliases/local expanded fields and provisional namespaces require real owner publication. No stub artifacts were invented.
- D082/D083: actual shared-credential scope/custody and new policy/horizon approval, distinct from source-readable existing reserve formulas and local SQLite behavior.
- D084: provider deletion/edit/filter-exit qualification remains unproved; conservative coverage/absence blocks remain.
- D102/D105/D110: bind approved per-series/measure/missed-instance policy where required; source-readable producer-specific ages and legacy sample rules are already recorded and are not blanket unknowns.
- New M57 claim/start/execution/retry/receipt-kind fields: schema/bindings are authored; numerical owner values absent from current Job schema cannot be guessed from timer intervals.
- Independent fix-diff/model verification is root-owned. No implementation, service activation, installation, old fixture changes, source-code changes, commits, pushes or tracker writes were made by this author.

## Did I fully develop this?

The17 review findings have explicit local author dispositions, and all12 machines have published operating bindings with individual event/envelope contracts. Focused boundary predicates and structural paths pass to their stated extent; the published strict document check passes. The remaining approvals, genuine external corpus/codec/provider qualification and independent fix verification above are not claimed complete.
