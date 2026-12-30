---
id: EVIDENCE-CHECKS
title: "Evidence design fix and qualification record"
type: value_object
object: value_object
---
# Evidence design fix and qualification record

Latest focused author correction: SR-006/FND-004 at root-integrated8b8c6cae, PR439, recorded in the final section. Prior focused author fix round was at c46be7a9. The independent round1 record disposed15 original findings as fixed and rejected2 old-schema availability assumptions; this round addresses the2 new findings SR-002/FND-005 and SR-005/FND-002 plus actual dependency publication. Original17 author dispositions are retained below as context. Review source documents under reviews/ are unchanged. Root owns independent fix verification, tracker dispositions, integration and approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Finding dispositions

These are author dispositions. The latest two fixes await independent fix-diff verification; this record is not self-approval.

| Finding | Authored disposition | Exact owning material/check |
|---|---|---|
| SR-001/FND-001 | Removed repository-file digest catalogue entirely | This document; no replacement tracking ledger |
| SR-001/FND-002 | Local clock domain/instance/start/retirement/restart bindings authored; typed clocks reference exact rules | EVIDENCE-CLOCKS; all12 operating_contract.clocks; old-boot negative |
| SR-002/FND-001 | One staged journal protocol: atomic append A, atomic case/disposition B, contiguous cursor C; original evidence cut durable | M55 T08/T09/T11/T12/T13/T14/T24; revised replay model and pre-checkpoint negative |
| SR-002/FND-002 | Success/failure/loss preserve latest Disabled schedule control | M57 T14/T15/T17/T18/T26/T30/T31; disabled completion countercase |
| SR-002/FND-003 | Outcome counts derive from immutable per-item receipt set; exact repeats inert, conflicting item receipt blocks | M63 T03/T04/T17/T19/T20/G63-6/G63-9; three-item duplicate countercase |
| SR-002/FND-004 | Attempt readback pins series/period/sealed revision/cut/target/original age; current slot ordered, historical never refreshes | M64 G64-8/T12–16; E261/E483; old-attempt/current-slot negatives |
| SR-003/FND-001 | Exact163 parsed leaves plus mode/alias/native/cadence join and closed port/cost/scope/ceiling profiles replace deferred enumeration | EVIDENCE-OPERATIONS; source base1d2a687c; private source note not a runtime dependency |
| SR-003/FND-002 | Published typed common_contract/common_revision now pin approved FR-020 at aba3ce767b18eb268c1bbbb18876d9297d0da7a9 | All12 operating_contract.common_contract/common_revision; no unsupported depends_on edge |
| SR-004/FND-001 | Generation conflict rejects authoritative requester use; only permitted dated display may survive | M50 T30→Incomplete, M51 T08; stale-generation negative |
| SR-004/FND-002 | Reservation consumed by durable before-send fence; crash/unknown fence stays charged, proven unconsumed only may refund | M53 T06/T07/T15/T16; consumed-fence refund negative |
| SR-004/FND-003 | Entity identity separated from immutable fact/version identity; changed revision is new fact, conflicts quarantine | M54 T02/T18/invariant4; changed-version duplicate negative |
| SR-004/FND-004 | Before/after periods bind application time, exact measure/population, unique samples and complete gap-free eligible windows | M66 T03/T07/T08/G66-5/G66-7; pre-change/gap/time-domain cases |
| SR-004/FND-005 | Recurring declaration ensures unique successor independently of close/lapse/waiver; D110 cannot be bypassed | M68 T18/T22/T23/recurrence contract; waiver/policy countercases |
| SR-005/FND-001 | Only M55 stage A raises E240; other machines request append and consume exact pending receipt before commit | M55 T09/T27; M63/M64/M66 emission/effect/inventory fixes; no recursive receipt append |
| SR-006/FND-001 | Absent/invalid/present cache lookup variants distinguish receipt time from observation metadata | E223 individual/registry/schema; fabricated-absence negative |
| SR-006/FND-002 | Unknown retry omitted and unarmed rather than fabricated | E460 individual/registry/schema; unknown-retry negative |
| SR-006/FND-003 | All65 per-kind artifacts plus12 local controller inputs use published uses_envelope;45 are Board-owned kinds and20 are explicitly named codec projections; optional occurred_at projects original occurrence; observed_at separately preserves original observation | Published0.12 shape validation; shared actual envelope corpus reference |
| SR-002/FND-005 | Classify new delivered/new cancelled/exact repeat/conflicting occupied slot before eligibility; exact QSL class tests separate same-target rows | M63 T03/T04/T17/T19/T20, receipt classification, revised safety model and3 meaningful mutant countercases |
| SR-005/FND-002 | Manually audit all292 complete Actor cells; retain qualified owners, move timing into guards, restrict exact event-producer joins | EVIDENCE-ACTORS, all12 registries/operations,774-tuple declarative conformance and2 negatives |

## Published type consumption and change evidence

Old consumed business module: installed spec-objects-business0.11.0; its released source tag resolves to8818fadbf6001dd1950cc2aa5703c874a90c3f16. New consumed module: spec-objects-business0.12.0 at published Git e8dc67c2fc852e5a40e6972e90e30474cb48d043 (SWM-1545/PR95), read only at /Users/peter/dev/worktrees/i53-published-machine-types/spec_objects_business. No shared installation/schema change occurred.

Read-only git diff --name-status v0.11.0 e8dc67c2 over the module schemas/manifest/README identified the consumed changes: new MachineOperatingContract, MachineActorBinding, MachineTransitionBinding, MachineGuardBinding, MachineGuardEvidence, MachineClockBinding, StateMachineFrontmatter, MachineGuardMode, MachineRowId and MachineUnknownDisposition; modified StateMachine, Transition, Event, OccurrenceTypeRef, ValueObject, OperationExpression and normalized field/clauses. The release also changes aggregate/domain/entity/graph/population/process/repository/variant types and adds schedule/recurrence/compensation/time types; those new object types are not authored here.

Consumer search: all12 spec/machines/M*.md now use operating_contract plus consumes/raises, unique per-event/actor/source/target operations, named derived-evidence clauses, authorities and clock bindings. The65 original per-kind artifacts now comprise45 Board-owned canonical kinds and20 distinctly identified Board codec projections (19 dev-team,1 Runtime); all retain uses_envelope, as do12 local controller inputs. Subject/effect/authority value objects qualify every binding without granting runtime permission. No implementation code consumes the new schema in this change; no Rust test/build is required or run for these declarative-only edits.

Private source-grounding resolved the local registry authoring gap from unchanged implementation base1d2a687c:163 exact parsed leaves, modes, aliases, native providers, Board job templates, actual source ceilings/ages and quota formulas are now normative registry entries. Existing source values are distinguished from T1 targets and pending owner approval.

## Reproducible structural and extraction checks

Use private published native Quire0.62.1 / engine0.75.0 and **five explicit readonly module roots**, as recorded in /Users/peter/dev/task-notes/i53-build-evidence/VALIDATION-STACK.md: business0.12.0, ISO0.30.0, process0.42.0, enterprise0.9.3, governance0.2.4. No ambient installed module is selected.

Command:
```text
/Users/peter/dev/task-notes/i53-build-evidence/tools/quire-0.62.1/quire validate --strict --module /Users/peter/dev/worktrees/i53-published-machine-types/spec_objects_business --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_artifacts_iso --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_artifacts_process --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_objects_enterprise --module /Users/peter/dev/task-notes/i53-build-evidence/tools/published-modules/spec_objects_governance 'spec/machines/M*.md' 'spec/contracts/events/E*.md' spec/contracts/EVIDENCE-EVENTS.md spec/contracts/EVIDENCE-ACTORS.md spec/contracts/M63-subject.md spec/contracts/EVIDENCE-CHECKS.md spec/contracts/EVIDENCE-OPERATIONS.md
```

Previous conversion strict validation over118 documents: exit0. Current focused strict validation covers82 changed metadata/body artifacts, exit0. After the final canonical T20 producer join correction, only M64/EVIDENCE-ACTORS/EVIDENCE-CHECKS were rechecked, exit0; M64 semantic extraction was rerun with empty diagnostics. The old event Timestamp OccurrenceTypeRef shape failure is cleared with this published module/binary stack. Shared registry diagnostics about unresolved legacy roles/edge types still print; they are retained as module-registry limits and are not suppressed or described as a complete registry. No document finding was returned.

Semantic extraction command shape:
```text
quire extract <same five --module roots> --semantic --repo agent-ix/ix-board=/Users/peter/dev/worktrees/i53-ix-board-evidence-spec --repo agent-ix/dev-team=/Users/peter/dev/worktrees/i53-shared-corpus --repo agent-ix/ix-build=/Users/peter/dev/worktrees/i53-ix-build-spec <machine-file>
```

All12 current extracts returned exit0 with approved common_revision and canonical event URIs retained; document semantic diagnostics are empty. Every operation and qualified clause occurs in exactly one typed transition row. Resolved targets separate different conditional destinations; M63 additionally partitions same-target item rows by its source-derived receipt class. Results after actor correction:

| Machine | States | Operating bindings = transition rows | Guard bindings | Clock bindings |
|---|---|---|---|---|
| M68 | 10 | 89 | 89 | 2 |
| M53 | 9 | 22 | 22 | 1 |
| M54 | 9 | 50 | 50 | 0 |
| M55 | 12 | 80 | 80 | 2 |
| M50 | 17 | 54 | 54 | 3 |
| M52 | 8 | 67 | 67 | 3 |
| M66 | 7 | 54 | 54 | 1 |
| M64 | 8 | 106 | 106 | 2 |
| M56 | 8 | 42 | 42 | 1 |
| M51 | 10 | 83 | 83 | 2 |
| M63 | 4 | 46 | 46 | 1 |
| M57 | 10 | 81 | 81 | 5 |

All91 referenced E kinds now use the exact canonical SemanticId from the actual merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607. The inspected actual Board evidence/shared/build roots contain78 corresponding per-kind artifacts; the other13 are ix-board E056–59/E079/E081–83/E161, ix-build E080, ix-relay E116 and ix-runtime E066/E493. This is a measured3-root corpus boundary, not a claim of global absence: root owns the combined program-corpus join. No invented targets/stubs were added. The45 Board-owned event artifacts and20 projections are distinct. Namespace publication is complete; peer issuer/consumer and inner-codec qualification are separate.

## Focused native formal checks

Existing native binary, interpreter only:
/Users/peter/.ix/ix-build/targets/petertitanfilament-driver-e95f099711af2426-160f72160c7129ae/release/fsl

Only modified models/checks and the affected structural projection were run for this focused fix; original M55 and unrelated negative rows below are retained prior-round evidence, not reruns. No compile/build/install/new executable harness was introduced. Native-run JSON requests and results are retained beside the FSL source.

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
| negativeSharedTargetGuard (revision2) |false |The old G63-9 insertion predicate admits an exact repeated receipt while T19 is eligible at the same target; this mutation fails disjointness |
| negativeCancelledOverlap |false |The old insertion predicate admits a new cancellation in delivered T04 as well as T17; this mutation fails disjointness |
| negativeConflictInsertion |false |Ignoring changed outcome at an occupied same-receipt slot permits insertion; exact receipt/outcome classification rejects it |
| Evidence-actor-bindings checkAll |true |774 actual typed tuples satisfy the manually audited292-row whole-role allowlist; every row represented |
| negativeInventedPrincipal |false |Former arrangement, timing and bare-Service principals have no admitted row binding |
| negativeCrossProducer |false |Probe worker cannot supply the Exporter E260 tuple |

The native CLI exits0 for a completed Boolean even when false; the value is the oracle. Models establish the stated finite predicates only, not arbitrary runtime transaction correctness, provider clock conversion, producer authenticity or implementation equivalence. M55 uses one immutable event/subject slot, payloads0..2, both original eligibility values and both interruption choices. Receipt partition exhausts32 occupancy/same-receipt/same-outcome/cancelled/known combinations and all16 row pairs at each cut; unknown admits none. The three mutants compute the rejected old/incorrect predicate rather than assert an unrelated false constant. Actor conformance uses774 projected tuples,292 independently audited row declarations and74 role labels; original pseudo-principals are outside the allowlist. Its parser S1 node cap is explicitly bounded at150000 after the default50000 cap was reached; interpreter execution completed. Safety model generations/items0..2, temporal instants0..9 and finite Boolean evidence represent exact boundary cases; they do not choose pending numeric policies. Publication ordering is checked with bounded period/cut0..2. Unknown and stale evidence cannot grant authority.

M52-protected-capacity model/source/request/results are unchanged by the fix; its previous true result and missing-reserve false result are retained without rerunning. It covered1,920 combinations of remaining0..4, outstanding0..2, common/protected reserves0..1, cost1..2 and four Booleans, plus a failing-dimension conjunction. It does not approve250/500/60s or prove cross-host store implementation.

## Structural path scope

The FSL graph projection is derived from the exact converted From/To rows, with event/actor alternatives retained as unique operating rows. It establishes structural reachability under enabling-guard assumptions, not guarded liveness. Pending approvals may make a structurally reachable state unavailable. There are112 states and774 operating bindings; source decision identities remain292 rows. Creation/refusal rows describe the documented initial/virtual creation boundary and cannot allocate a durable subject on refusal.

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

- Approved common pin is resolved: FR-020 at aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must still verify the exact approved local model/deployment binding; the mere presence of a typed pin grants no authority.
- Canonical namespaces/publication are resolved by merged d17b591747af216e08640e344bb2626105a05607, with the13 measured corpus-boundary kinds listed above subject to root combined-corpus reconciliation. Actual normative codec inputs still missing are the exact logical-reference/nested owner records and renamed/expanded-field decoder agreements listed in each per-kind Shared catalogue codec agreement section, including the exact envelope clock-qualified occurred_at to original-occurrence Timestamp projection (with no reception-time fallback). These are precise mapping dependencies, not permission to substitute text/zero or coerce timestamps. Conformance testing of a decoder once defined belongs to future implementation qualification.
- D082/D083 are now provisionally adopted under the current decision register: existing Relay Redis second-level background reservations,250/500 request reserves and60s positive-capacity evidence horizon bounded by reset, subject to owner override. Existing source formulas remain separate evidence.
- D084 definition is complete as a conservative provider qualification assumption in M54: missing proof denies only authoritative absence or dependent interval completion, retaining watermark/gap and independently observed positives. Future provider contract evidence (edits/deletes/filter exits/order/overlap/cursors) is implementation qualification, not a blocker on authoring this SPEC or authorization to resume code/fixtures. An actually absent adapter-specific overlap/skew value is a separate normative input for that adapter only.
- D102/D105 parameter definitions are complete with values deliberately unset until before CODE, not SPEC holds; see EVIDENCE-PARAMETERS. D110 now provisionally declares lapse for wake/triage with explicit triage carry permitted, subject to owner override. Source-readable producer ages/legacy sample rules do not become blanket defaults.
- New M57 claim/start/execution/retry/receipt-kind fields: schema/bindings are authored; numerical owner values absent from current Job schema cannot be guessed from timer intervals.
- Independent fix-diff/model verification is root-owned. No implementation, service activation, installation, old fixture changes, source-code changes, commits, pushes or tracker writes were made by this author.

## Did I fully develop this?

The original17 dispositions and both new findings have explicit author outcomes, and all12 machines have published operating bindings with individual event/envelope contracts. Focused boundary predicates and structural paths pass to their stated extent; the published strict document check passes. The remaining approvals, genuine external corpus/codec/provider qualification and independent fix verification above are not claimed complete.

## Approved common and catalogue consumption delta

The machine common binding moved from reviewed/unapproved dev-team2e72f7cbee97e5135a7c0db2da60fccd33b204ea to approved main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Read-only diff shows FR-020 now requires one operating_contract.common_contract/common_revision pair, explicitly makes depends_on unnecessary, specifies one uses_envelope edge, updates the managed M06 example and adds real E001–E009 declarations. All12 metadata pins/narratives consume the exact approved pair; no duplicate dependency edge was added. Reviewed147 at784175a subsequently merged as d17b591747af216e08640e344bb2626105a05607. Its actual61 shared event declarations and Owner/Event SemanticId index are read from /Users/peter/dev/worktrees/i53-shared-corpus. Read-only diff of FR-020 and envelope from aba3 to d17b is empty, so common_revision remains aba3. These are readonly source consumers; no shared install, source edit or implementation pin moved.

The namespace map in EVIDENCE-EVENTS enumerates all91 referenced kinds. Shared schedule E243–248/E460–462, measurement E260–262/E482–484 and assessment E271–273/E491 target dev-team. E493 targets ix-runtime. Their local artifacts now have distinct E###-board-codec IDs and references to the sole canonical event. Other local events retain their actual Board IDs. No local projection can satisfy an absent canonical declaration.

Focused execution commands use native fsl check/run --engine interpreter (for run) with --limit s1.nodes=150000 for the actor model, no compile/build. Current safety checkAll is true; same-target duplicate/cancelled/conflict mutation results are false; actor checkAll is true and both actor mutations false. Existing M52/M55 and unrelated original safety negatives were not rerun. The actual774-row From/To set equals all351 graph model pairs exactly; graph checkAll rerun is true for all112 structural path/nonterminal-exit witnesses. The graph source/pair set did not change. Strict validation retains the13 known upstream registry diagnostics separately from document findings.

## Focused occurrence correction: SR-006/FND-004

Author disposition: fixed locally, awaiting independent changed-rule verification at base8b8c6cae. The prior rule incorrectly assigned event occurred_at to receipt/observed_at. All65 numbered artifacts,12 internal controller inputs and EVIDENCE-EVENTS now declare occurred_at as an optional original-occurrence Timestamp projection and observed_at as a separate required original observation Timestamp. All77 individual schemas and65 registry branches permit occurrence omission structurally and require observed_at; the mandatory reader rule still requires the exact occurrence projection when known and supported. E223 separately distinguishes lookup event occurrence, original observation and cached collected_at. No machine/actor/state/clock-profile or canonical event identity changed. Review records are untouched.

Published business FR-023 at e8dc67c2fc852e5a40e6972e90e30474cb48d043 explicitly requires envelope-bound occurrence to project original occurrence and permits an optional projection for declared unknown. A qualified codec must define the actual source path, clock domain and conversion; this fix does not equate a JsonObject with a Timestamp or supply a new clock profile. A catalogue-declared unknown is retained in its existing envelope representation and has no scalar occurrence only when the qualified codec supports that exact representation. Unsupported/undeclared unknown, unresolved known projection or divergent value is held/unqualified for dependent interpretation. Neither reception nor replay supplies missing occurrence, changes the original observed_at, or mutates event identity.

Focused declarative evidence: Evidence-occurrence-projection.fsl enumerates384 combinations of known/qualified/unknown-declared/unknown-codec/original-observation-preserved/identity-preserved/envelope-preserved Booleans and three candidate projections (omitted, original10:00, reception10:01). checkAll also explicitly preserves known10:00 despite observation10:01, omits a supported declared unknown, and denies unsupported/undeclared unknown and known-but-unqualified projection. negativeKnownSubstitution executes a mutant choosing reception instead of known occurrence; negativeUnknownFallback executes a mutant filling unknown from reception. Both return false. negativeUnsupportedUnknown and negativeChangedIdentity return false. The symbol labels are bounded witnesses, not runtime clock profiles or a claimed wire codec. Native check and the five interpreter runs are the only formal checks for this delta; prior models and graph checks were not rerun. Requests/results are retained beside the source.

Changed-rule validation scope is79 Markdown artifacts:65 numbered event declarations/projections,12 internal inputs, EVIDENCE-EVENTS and this record. The five published explicit module roots are unchanged. Semantic extraction targets the77 changed event artifacts plus registry; extraction success establishes normalized optional occurrence/observation fields, not source codec qualification or temporal truth. Existing13 upstream registry diagnostics are retained separately from document findings.

Observed occurrence-delta checks: strict validation of all79 changed Markdown artifacts exited0;78 semantic event/registry extractions exited0 with diagnostics[]. Readback confirmed occurred_at lower/upper0/1 and observed_at required in all78 normalized field sets, plus matching optional-occurrence/required-observation rules in77 individual JSON schemas and65 registry branches. Only the13 existing upstream registry messages were printed. Native FSL check exited0 at S4; checkAll completed true and all four named mutation/adverse cases completed false (each interpreter CLI exit0 denotes completed computation). git diff --check returned exit0 with no output. Review artifacts, machines, implementation, clock profiles, old fixtures and prior formal models remain unchanged in this delta.

## Canonical interface and current decision completion pass

After accepted316add7d, the45 owned canonical E### declarations were compared against published FR-1546 at b502f71fe0ca1480870149812fbf4231b72cb0d3. Exact logical names/types/presence now occupy those canonical artifacts; their previous expanded fields are45 distinctly named E###-board-codec artifacts. Together with20 existing external-kind projections there are65 local codec artifacts. EVIDENCE-EVENTS canonical E### definitions/branches now carry exact canonical fields, while E###-board-codec definitions and BoardDecodedView are separate local representations with a projection_id and original canonical_event identity. EVIDENCE-INTERFACES records the complete65-row old→canonical/projection and field/presence/enum manifest. Machine event IDs stay canonical and local predicates require named qualified decoding. Own canonical declarations are delivered, not reported as external gaps. Known/unknown occurrence and original observation rules are preserved. Truth remains true/false/unknown; a narrower Boolean selector cannot turn unknown into false.

The shared E491 delta was read without changing its detached source checkout. Local finding_dispositions now preserves ordered canonical finding_actions, original finding attribution, action+owner or no-action reason per finding, and verified-empty-only semantics; E491 supplies no M66 publication or M68 disposition authority. Exact inner FindingAction remains with M67 owner codec qualification.

Current source decisions supersede prior pending descriptions: D082 adopts second-level shared-production-credential background reservation in existing Relay Redis; operator admission retains server evidence/common reserve/backoff. D083 adopts initial request common reserve250, additional operator reserve500 and60s positive-evidence horizon bounded by reset. D110 adopts lapse for wake/triage with explicit triage carry permitted. All are coordinator-provisional and allow explicit owner override. D102 and D105 declare per-series freshness and per-measure coverage/window values unset until before the code ticket, rather than holding SPEC. EVIDENCE-PARAMETERS names exact parameter keys, units, owners and activation gates; unsupported M57 job bounds remain named per-job owner inputs, never inferred from timer intervals. M52-T12 wording was restored to its original unconditional authenticated response handling: a new response does not end active backoff.

Focused native Evidence-policy-bindings checkAll completed true across576 bounded request admission combinations and explicit policy/parameter/Truth witnesses. Its common-reserve bypass, shared-store bypass, implicit wake-carry, unset activation and unknown-as-false mutations/adverse cases completed false. It checks one-request admission at the adopted request floors, not all provider dimensions or store implementation. Prior models were not rerun; no state/actor/From-To projection changed. The M66 first8-document canonical/projection probe and semantic E269 extraction passed. Current changed-scope strict129-document validation passed before this final report update; final targeted validation/extraction and exact manifest readback follow below.13 upstream registry warnings remain separately scoped. Current interface/policy delta awaits root-owned independent focused review; accepted historical behavioral findings are not replayed.

Final completion-pass checks: strict validation of130 changed Markdown artifacts exited0, with13 known upstream registry messages only.125 focused semantic extractions (110 canonical/projection events,12 machines, registry, interface manifest and parameter declaration) exited0 with diagnostics[]. Readback found45 owned canonical artifacts,65 distinct local projection artifacts,65 exact canonical registry branches,65 separate decoded-view branches and19 required canonical collection properties; all payload names/requiredness/closed enums matched the actual b502 catalogue rows. Machine bindings remain774 guards/rows,112 states and351 From/To pairs; no machine consumes a local codec ID. Native new-policy model true/five negative results false. git diff --check exited0 with no output. The private12-ticket/50-criterion acceptance matrix is task-notes/i53-build-evidence/evidence-acceptance-matrix.md; it is an integration aid, not normative runtime configuration or a tracker write.

## Declared role, task-kind and case follow-up

From merged Board598c667b, all12 machines retain their states, event inventories and774 local actor slot IDs. Each qualified clause now compares the selected slot, explicit new_action/recorded_fact phase, phase-qualified authority and exact assignment/autonomous context. EVIDENCE-AUTHORITY resolves the actual M12 Assignment and AssignmentCaseBinding without another role registry or shared CaseBinding redefinition. Workflow role/task-kind definitions are open data:12 workflow aliases,2 contextual predicates and60 native profiles are declared in EVIDENCE-ACTORS. Current acting grants and original fact authority are distinct. Native retention/idempotent receipt/reconciliation preserves authentic original facts after old workflow revocation and authorizes no new workflow/provider effect. Receipt/adoption/dispatch/native-seat prerequisites apply only under their actual governing owner profile; assignment authority binds at owner issuance.

Local guards now qualify M55 review proposal/disposition capability, M56 observation requester, M57 job owner, M64 series owner, M66 proposer/withdrawal/judgement and M68 role/task-kind/case duties. M63 resolves declared source/task-kind/case lifecycle profiles; M06/M43 and real plan/ticket records remain existing profiles with independent owners, not the universe of case kinds. E243/E257/E274 expanded codecs carry actual owner/population/duty bindings; optional legacy labels/session/numeric epoch or conditional plan revision never fabricate canonical Role, ticket, plan, M12 epoch or native-seat evidence. All65 canonical registry payloads are unchanged; only distinctly named local projections are extended.

Evidence-declared-bindings.fsl passed native S4 checking and interpreter checkAll=true:32 role×kind×case×context×phase witnesses, all74 profile classifications,11 new-action authority defects,8 role/kind/case/scope pin faults and explicit native/autonomous/history/conditional-receipt cases. Ten focused weakened-rule controls completed false: name/self-grant; kind/case substitution; revoked new action; native impersonation; absent-assignment fallback; universal adoption; fresh request disguised as historical; revocation erasing fact retention; historical retention granting new effect; later grant replacing original authority. The refreshed actor profile transcription returned true for774 tuples/292 rows; historical fragment/cross-producer controls returned false, using explicit s1.nodes=150000. These models assume positively qualified authentication/owner readback and protected compare; they do not prove implementation, codecs, storage or external authority. No previous graph, quota, replay, occurrence or policy model was rerun: graph topology and those rules are unchanged. Published-stack changed-document validation/extraction and exact counts are recorded in the private generic-evidence-disposition note; root owns independent focused review and integration.
