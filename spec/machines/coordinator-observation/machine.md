---
id: M08-CoordinatorObservation
title: Coordinator observation
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E056
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/ix-board/E057
  - type: consumes
    target: ix://agent-ix/ix-board/M08-DeadlineElapsed
  - type: consumes
    target: ix://agent-ix/ix-board/E058
  - type: consumes
    target: ix://agent-ix/ix-board/M08-EvaluationRequested
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/M08-CollectorEnded
  - type: raises
    target: ix://agent-ix/ix-board/E059
  - type: raises
    target: ix://agent-ix/ix-board/E058
operating_contract:
  owner: ix://agent-ix/ix-board/BoardCoordinatorCheck
  subject: ix://agent-ix/ix-board/BoardCoordinatorObservation
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Opened
  terminal_states: [ACTION_REQUIRED, WAITING, CLEAR, NO_READY_WORK, UNKNOWN]
  actors:
    - id: collector
      authority: ix://agent-ix/ix-board/BoardCollector
    - id: supervisor
      authority: ix://agent-ix/ix-board/BoardObservationSupervisor
    - id: evaluator
      authority: ix://agent-ix/ix-board/BoardObservationEvaluator
  transitions:
    - id: M08-T03
      operation: RecordObservationStarted
      guard_mode: clause
      event: ix://agent-ix/ix-board/E057
      actor: collector
      permitted_effects: []
      emitted_events: []
    - id: M08-T04
      operation: RecordStartDeadline
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-DeadlineElapsed
      actor: supervisor
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T05
      operation: ReadSealedCut
      guard_mode: clause
      event: ix://agent-ix/ix-board/E058
      actor: collector
      permitted_effects: []
      emitted_events: []
    - id: M08-T06
      operation: ReportGlobalGap
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-EvaluationRequested
      actor: evaluator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T07
      operation: ReportDueActions
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-EvaluationRequested
      actor: evaluator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T08
      operation: ReportPending
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-EvaluationRequested
      actor: evaluator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T09
      operation: ReportExhaustion
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-EvaluationRequested
      actor: evaluator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T10
      operation: ReportClear
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-EvaluationRequested
      actor: evaluator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
    - id: M08-T11
      operation: RecordSourceFailure
      guard_mode: clause
      event: ix://agent-ix/ix-board/E228
      actor: collector
      permitted_effects: []
      emitted_events: []
    - id: M08-T12
      operation: SealAtDeadline
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-DeadlineElapsed
      actor: supervisor
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E058]
    - id: M08-T13
      operation: RecordCollectorLoss
      guard_mode: clause
      event: ix://agent-ix/ix-board/M08-CollectorEnded
      actor: supervisor
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E059]
  guards:
    - clause: BudgetEstablished
      evidence:
        - fact: ix://agent-ix/ix-board/E057
          authority: ix://agent-ix/ix-board/BoardCollector
      on_unknown: wait-for-evidence
    - clause: StartDeadlineMatches
      evidence:
        - fact: ix://agent-ix/ix-board/M08-DeadlineElapsed
          authority: ix://agent-ix/ix-board/BoardObservationSupervisor
      on_unknown: wait-for-evidence
    - clause: CutMatches
      evidence:
        - fact: ix://agent-ix/ix-board/E058
          authority: ix://agent-ix/ix-board/BoardCollector
      on_unknown: wait-for-evidence
    - clause: VerdictUnknown
      evidence:
        - fact: ix://agent-ix/ix-board/M08-EvaluationRequested
          authority: ix://agent-ix/ix-board/BoardObservationEvaluator
      on_unknown: wait-for-evidence
    - clause: VerdictActionRequired
      evidence:
        - fact: ix://agent-ix/ix-board/M08-EvaluationRequested
          authority: ix://agent-ix/ix-board/BoardObservationEvaluator
      on_unknown: wait-for-evidence
    - clause: VerdictWaiting
      evidence:
        - fact: ix://agent-ix/ix-board/M08-EvaluationRequested
          authority: ix://agent-ix/ix-board/BoardObservationEvaluator
      on_unknown: wait-for-evidence
    - clause: VerdictExhausted
      evidence:
        - fact: ix://agent-ix/ix-board/M08-EvaluationRequested
          authority: ix://agent-ix/ix-board/BoardObservationEvaluator
      on_unknown: wait-for-evidence
    - clause: VerdictClear
      evidence:
        - fact: ix://agent-ix/ix-board/M08-EvaluationRequested
          authority: ix://agent-ix/ix-board/BoardObservationEvaluator
      on_unknown: wait-for-evidence
    - clause: SourceFailureMatches
      evidence:
        - fact: ix://agent-ix/ix-board/E228
          authority: ix://agent-ix/ix-board/BoardCollector
      on_unknown: wait-for-evidence
    - clause: CollectionDeadlineMatches
      evidence:
        - fact: ix://agent-ix/ix-board/M08-DeadlineElapsed
          authority: ix://agent-ix/ix-board/BoardObservationSupervisor
      on_unknown: wait-for-evidence
    - clause: CollectorLossMatches
      evidence:
        - fact: ix://agent-ix/ix-board/M08-CollectorEnded
          authority: ix://agent-ix/ix-board/BoardObservationSupervisor
      on_unknown: wait-for-evidence
  clocks:
    - id: source_run_deadline
      authority: ix://agent-ix/ix-board/BoardObservationSupervisor
      starts_on: ix://agent-ix/ix-board/E056
      expires_as: ix://agent-ix/ix-board/M08-DeadlineElapsed
      duration_rule: ix://agent-ix/ix-board/M08-ClockBudget
      cancel_on: [ix://agent-ix/ix-board/E059]
---
# M08 · Coordinator observation

Specification draft for SWM-1568. FR-020 supplies the common operating contract. FR-1546 supplies the numbered event fields and canonical owner URIs. The owning repository's typed event definition is required to resolve each URI. Event URIs establish no provider or event-publishing authority. The empty external effect lists grant no provider actuation. Operations describe Board records and verified readback.

Decisions D-031/D-032 and cross-check X-006 govern the global gap and remote producer qualifications.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Opened: E056 creation
    Opened --> Observing: T03 accepted budget
    Opened --> UNKNOWN: T04 start deadline
    Observing --> Observing: T05 immutable seal / T11 source gap / T12 bounded cutoff
    Observing --> UNKNOWN: T06 global gap or T13 loss before seal
    Observing --> ACTION_REQUIRED: T07
    Observing --> WAITING: T08
    Observing --> NO_READY_WORK: T09
    Observing --> CLEAR: T10
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| budgetEstablished | Boolean | 0..1 | |
| startDeadlineMatches | Boolean | 0..1 | |
| cutMatches | Boolean | 0..1 | |
| verdictUnknown | Boolean | 0..1 | |
| verdictActionRequired | Boolean | 0..1 | |
| verdictWaiting | Boolean | 0..1 | |
| verdictExhausted | Boolean | 0..1 | |
| verdictClear | Boolean | 0..1 | |
| sourceFailureMatches | Boolean | 0..1 | |
| collectionDeadlineMatches | Boolean | 0..1 | |
| collectorLossMatches | Boolean | 0..1 | |

## Invariants

Each property is an attributed normalized guard for the exact evidence cut. True qualifies its clause. Proven false records refusal. An unavailable property remains unknown and prevents selection under FR-020, even if another potentially applicable guard is true.

### BudgetEstablished

```filament
self.budgetEstablished = true
```

### StartDeadlineMatches

```filament
self.startDeadlineMatches = true
```

### CutMatches

```filament
self.cutMatches = true
```

### VerdictUnknown

```filament
self.verdictUnknown = true
```

### VerdictActionRequired

```filament
self.verdictActionRequired = true
```

### VerdictWaiting

```filament
self.verdictWaiting = true
```

### VerdictExhausted

```filament
self.verdictExhausted = true
```

### VerdictClear

```filament
self.verdictClear = true
```

### SourceFailureMatches

```filament
self.sourceFailureMatches = true
```

### CollectionDeadlineMatches

```filament
self.collectionDeadlineMatches = true
```

### CollectorLossMatches

```filament
self.collectorLossMatches = true
```

## Operations

### RecordObservationStarted

Record the exact start receipt and source budget against this run.

Pre: BudgetEstablished

### RecordStartDeadline

Publish the named RosterUnavailable deadline cause when no usable roster was established.

Pre: StartDeadlineMatches

### ReadSealedCut

Read back one immutable cut. A later provider result belongs to a later check.

Pre: CutMatches

### ReportGlobalGap

Publish one result with the qualified global gap and usable diagnostics.

Pre: VerdictUnknown

### ReportDueActions

Record ordered actions and their evidence. Grant no provider operation.

Pre: VerdictActionRequired

### ReportPending

Publish the due-free pending reasons and their exact gaps.

Pre: VerdictWaiting

### ReportExhaustion

Report complete ready-queue exhaustion against this exact observation.

Pre: VerdictExhausted

### ReportClear

Publish complete coverage with no due or pending conditions.

Pre: VerdictClear

### RecordSourceFailure

Retain a qualified failure only against dependent facts and before sealing.

Pre: SourceFailureMatches

### SealAtDeadline

Stop dispatching reads and seal the original partial evidence cut within the publication reserve.

Pre: CollectionDeadlineMatches

### RecordCollectorLoss

Publish RosterUnavailable collector-failed when there is no durable usable cut.

Pre: CollectorLossMatches

## States

| State | Description |
|---|---|
| Opened | A check was requested with a source run ID and exact deadline. |
| Observing | The collector acquires one immutable evidence cut under one shared budget. |
| ACTION_REQUIRED | At least one verified due action is justified by the observation. |
| WAITING | No verified action is due and execution, a pending condition, or a scoped gap remains. |
| CLEAR | Complete coverage establishes no action and no pending condition. |
| NO_READY_WORK | Complete ready-queue evidence proves scoped exhaustion. |
| UNKNOWN | One of the closed global gaps defeats the observation's decision. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Opened | Observing | RecordObservationStarted | BudgetEstablished | |
| Opened | UNKNOWN | RecordStartDeadline | StartDeadlineMatches | |
| Observing | Observing | ReadSealedCut | CutMatches | |
| Observing | UNKNOWN | ReportGlobalGap | VerdictUnknown | |
| Observing | ACTION_REQUIRED | ReportDueActions | VerdictActionRequired | |
| Observing | WAITING | ReportPending | VerdictWaiting | |
| Observing | NO_READY_WORK | ReportExhaustion | VerdictExhausted | |
| Observing | CLEAR | ReportClear | VerdictClear | |
| Observing | Observing | RecordSourceFailure | SourceFailureMatches | |
| Observing | Observing | SealAtDeadline | CollectionDeadlineMatches | |
| Observing | UNKNOWN | RecordCollectorLoss | CollectorLossMatches | |

## Guard evidence

| Clause | Verified predicate |
|---|---|
| BudgetEstablished | Exact source run, resolved selector, pinned program revision and current acquisition budget, including publication reserve. |
| StartDeadlineMatches | Exact matching start deadline and run, with no accepted competing start and no established readable roster. |
| CutMatches | Same run, revision and evaluation instant; attributable coverage and rows within the shared budget. |
| VerdictUnknown | The qualified local evaluation fact for this exact sealed cut has discriminator UNKNOWN. |
| VerdictActionRequired | The same qualified local evaluation fact has discriminator ACTION_REQUIRED. |
| VerdictWaiting | The same qualified local evaluation fact has discriminator WAITING. |
| VerdictExhausted | The same qualified local evaluation fact has discriminator NO_READY_WORK. |
| VerdictClear | The same qualified local evaluation fact has discriminator CLEAR. |
| SourceFailureMatches | Authentic owning adapter, matching run and source operation, affected keys in the unfrozen cut, inside the acquisition deadline. |
| CollectionDeadlineMatches | Exact run, acquisition deadline and clock match, cutoff reached and no competing accepted seal. Publication reserve starts when acquisition stops. |
| CollectorLossMatches | Verified loss of this run's collector generation plus absence of a durable usable cut. A durable earlier seal is evaluated by original identity. |

## Verdict partition

T2 §3 and T3 §7.5 require one immutable evidence cut and evaluation time. Priority is expressed as disjoint predicates rather than transport arrival order. Filtering cannot redefine the pinned roster or program scope.

The owning evaluator derives one discriminator before T06–T10 are considered. Its authenticated local EvaluationRequested fact binds the exact run, sealed cut and evaluation time, plus the qualified result variant and its evidence. Once that fact is current, only the matching variant's guard is true; each competitor is verified false. A qualified UNKNOWN result carrying a closed global gap still authorizes publishing E059. Other rows do not reread missing action, pending or coverage evidence as unknown guards, which would suppress the diagnostic result under FR-020. If the evaluation fact or discriminator is missing, unqualified or stale, none of these rows publishes E059. The unknown transition-authority result and verified observation result UNKNOWN are distinct.

| Verdict | Disjoint predicate |
|---|---|
| UNKNOWN | The existing closed global gap is RosterUnavailable, PlanUnavailable or NoReadableLanes. Use that order for one primary cause and retain the other diagnoses. |
| ACTION_REQUIRED | No global gap and at least one due, authorized action is independently verified on this cut. |
| WAITING | No global gap or due action and a pending obligation, execution, wait, hold, grace period, local gap or incomplete dependent fact remains. |
| NO_READY_WORK | No global gap, due action or pending condition, with complete proof of ready-queue exhaustion on this exact scope. |
| CLEAR | No global gap, due action or pending condition, with complete coverage and the ready-queue exhaustion case inapplicable. |

An unavailable mandatory scope or workspace that defeats plan validation belongs to PlanUnavailable. An empty or invalid roster is RosterUnavailable. A verified roster of parked or paused lanes is readable; it produces a pending hold. A missing binding, remote activity summary, ticket, branch, PR, blocker, wake or duty is local if independent global evidence remains usable. Missing evidence preserves its exact dependent gap and can never prove absence or exhaustion. If report input cannot establish a due action, list the relevant gap. A reported due action has no authority to dispatch, change case state, consume a claim, register a wake, release Stop or settle an obligation. M11/M14 retain independent decision and effect boundaries.

## Evidence and bindings

M08 starts once on E056 after the selector resolves and the exact run exists. Unknown selectors return a scoped refusal without creating an observation. Source failure/deferral is local unless it defeats a qualified global predicate. Authorized timer expiry produces an exact source failure or sealed partial report; it never asserts a coordinator case move. If the original collector died before it established a usable cut, the supervisor can assert RosterUnavailable(collector_failed) only after qualifying that exact failure and missing seal. A durable seal always wins over a competing failure replay. A later invocation cannot invalidate a result already recorded for this caller. M56 independently orders current publication while preserving each run's result.

| Kind | Candidate payload and authority |
|---|---|
| E056 | Coordinator, scoped Stop hook or cadence. run:SourceRun, program:Program and deadline:DeadlineRef. Qualified creation binds the exact original identity. |
| E057 | Board collector. run:SourceRun, revision:ProgramRevision and source_budget:BudgetRef. |
| E058 | Board collector. observation:Observation, coverage:Coverage, lane_rows:LaneObservation[] and evidence_references:EvidenceRef[]. The candidate envelope must retain original run and evaluation time. |
| E059 | Board evaluator. verdict enum, reasons:Reason[], actions:ActionRecordRef[], holds:HoldRef[] and layer:DecisionLayer, bound to the immutable report and original observation/run. |
| E228 | Owning adapter. operation:SourceOperation, failure_category:SourceFailureKind and affected_keys:CacheKey[]. |
| E229 | Source/budget controller. operation:SourceOperation, reason:Reason and retry_at:Instant?. Direct M08 consumption is a candidate only. Consume qualified M50 provenance within the sealed cut pending catalogue agreement. |
| Other input sources | M03 program, M04 plan, M09 control, M10 lane summaries, M11 due decision, M13 capacity, M14 dispositions, M24 waits and M50–M56 acquisition and publication. E001/E002 are source-owned observation/expiry facts. |
| Board-local fact proposals | EvaluationRequested binds run:SourceRun, observation:Observation, cut:EvidenceRef, evaluation_at:Instant, the closed qualified verdict discriminator and its variant-specific evidence. DeadlineElapsed binds run, deadline:DeadlineRef, clock_instance:ClockRef, stage enum and observed_at. CollectorEnded binds run, collector_generation:ProviderGeneration and provider_receipt:ProviderReceipt. They require approved binding and are not numbered catalogue authority. |

Each result supplies observation identity, program and revision, a reason line, lane rows for the pinned roster, parked lanes, assignments and epochs, verified actions, open obligations, gaps with owners, waits, lowest unfinished layer, movement since the prior comparable observation, and source coverage/costs. When roster proof is absent, identify retained diagnostics and label coverage incomplete. Output exit status zero means no immediate action in this observation; it cannot release Stop or settle M07.

For an assignment-dependent finding or action, the sealed cut joins the current M12 record to the exact role definition and revision, task kind definition and revision, and case of that kind and case revision. The M11 result and applicable policy must match that binding. A missing declaration or mismatch is a scoped evidence gap. Keep it in the observation and withhold the dependent action. The coordinator label denotes authority to request this observation under the governing program.

## Budget and proposed decisions

The M08 supervisor owns a bounded monotonic clock scoped to this run. T2 §5 supplies a 30-second absolute deadline with two seconds for publication/output. Reserve at most 28 seconds for acquisition. Relay receives up to three seconds and candidate branch resolution at most two within the shared window; at most four repo readers overlap. No remote commands, SSH, other-team sessions, parent or child transcripts or per-lane additional remote calls. Limit lane-specific activity/control/wait data and assignment index separately to 32 KiB each and shared plus lane data to 64 MiB. Relay observation has at most four physical requests and the T1 workspace at most eight. Candidate GitHub reads have at most 32 total and two pages per candidate under the shared grouped rule. Core classifier uses no Prometheus query. Unknown or incomplete enforced coverage produces a typed source gap, not a default zero.

A replacement starts a new observation and deadline. Reap outstanding work at cutoff, seal the original partial cut and evaluate within the reserved budget. D-031 puts verified collector loss with no roster in the existing RosterUnavailable cause. If publication fails, retain the original publication identity and report a named failure to the caller rather than pretending a result exists. D-032 treats unqualified Runtime or Relay remote activity as an explicit local gap when other lanes are usable. A cut with that gap cannot establish CLEAR or NO_READY_WORK. Producer qualification remains a runtime obligation.

## Invariants and row qualification

OneResult applies to each run with an available terminal report. EvidenceIsLocal scopes failed sources to their dependent reads. ObservationDoesNotMoveWork excludes provider effects and case progression. ActionNeedsEvidence requires a current verified authority for every listed action. NoLostObligation preserves unexplained or omitted source facts as gaps. BoundedObservation joins all adapters to the same deadline before dispatch.

| Rows | Positive fixture and refusal counterpart |
|---|---|
| T01/T02 | Valid selector opens a new run; invalid selector returns a typed refusal without an observation. Exact replay returns the original run. |
| T03/T04 | Accepted bounded acquisition reaches Observing; a qualified start-time cutoff before a usable roster yields UNKNOWN. A stale clock or concurrently accepted start cannot take that old cutoff path. |
| T05 | One matched immutable seal wins. Late source results, wrong revision and competing seal cannot extend the cut. |
| T06 | An authenticated sealed UNKNOWN discriminator for a known global gap authorizes E059 with four false competitors, even if action and coverage facts are absent. The same raw observations without a qualified current discriminator authorize no report. |
| T07 | Verified authorized due action wins over unrelated local gap. Unverified action stays a gap. |
| T08 | Pending wait, scope-local coverage, due grace and parked control each yield WAITING without posting an action. |
| T09 | Complete ready-queue exhaustion ends this run. Incomplete scope yields a pending gap instead. |
| T10 | Complete no-due/no-pending coverage outside exhaustion yields CLEAR. It cannot set M07 Settled. |
| T11/T12/T13 | Scoped failure preserves unrelated facts; cutoff yields a partial cut; verified unsealed collector loss after readback is separate from failure after an accepted seal. |
| T14 | A racing later observation cannot reopen or overwrite this run. M56 independently compares publication revisions. |

The FSL model checks all 256 combinations of normalized reported facts and witnesses acquisition and terminal paths. It checks the discriminator makes the five guards decidable and disjoint and a missing or stale discriminator leaves each guard unknown. Source custody, timing caps and provider publication are separate qualification tests.

## Reachability and implementation

E056 creates Opened. T03 reaches Observing. T04 reaches UNKNOWN on qualified start timeout. T05 seals the original cut and exactly one T06–T10 verdict completes it. T12 forces a seal; T13 supplies the qualified unsealed-loss exit. Source faults before seal never erase original rows. T14 is M56's publication behavior, not a new machine move. Adjacent FSL checks the bounded outcome partition and reachable result paths; it abstracts publication and source-provider coverage as evidence.

Keep coordinator command and storage interfaces. Replace coordinator/live.rs collection with bounded facts and store.rs verdict short-circuits with this partition. Remove lead::prefetch_program, continuation_gap, check-path annotate and independent completion classification. Keep explicit diagnostic transcript collection outside periodic checks. A report is one observation, not a pass move.

## Did I fully develop this?

The draft defines the closed global gap, exact verdict partition, budgets, provenance and evidence retention. Final catalogue authority for scope and timer bindings, actual provider coverage, and independent review remain separate.
