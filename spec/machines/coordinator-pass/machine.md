---
id: M07-CoordinatorPass
title: Coordinator pass
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E050
  - type: consumes
    target: ix://agent-ix/ix-board/E059
  - type: consumes
    target: ix://agent-ix/ix-board/E092
  - type: consumes
    target: ix://agent-ix/dev-team/E006
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/ix-board/M07-BeginRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M07-ProgressRequested
  - type: consumes
    target: ix://agent-ix/ix-runtime/E122
  - type: consumes
    target: ix://agent-ix/ix-runtime/E126
  - type: consumes
    target: ix://agent-ix/ix-runtime/E127
  - type: consumes
    target: ix://agent-ix/ix-runtime/E377
  - type: consumes
    target: ix://agent-ix/ix-board/M07-SettlementRequested
  - type: consumes
    target: ix://agent-ix/ix-board/E024
  - type: consumes
    target: ix://agent-ix/ix-board/E025
  - type: consumes
    target: ix://agent-ix/ix-board/M07-RetirementSettlementRequested
  - type: raises
    target: ix://agent-ix/ix-board/E051
  - type: raises
    target: ix://agent-ix/ix-board/E052
  - type: raises
    target: ix://agent-ix/ix-board/E053
  - type: raises
    target: ix://agent-ix/ix-board/E054
  - type: raises
    target: ix://agent-ix/ix-board/E055
operating_contract:
  owner: ix://agent-ix/ix-board/BoardCaseController
  subject: ix://agent-ix/ix-board/BoardCoordinatorPass
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Opened
  terminal_states: [Settled]
  actors:
    - id: coordinator
      authority: ix://agent-ix/ix-board/CoordinatorAssignment
    - id: controller
      authority: ix://agent-ix/ix-board/BoardCaseController
  transitions:
    - id: M07-T03
      operation: Begin
      guard_mode: clause
      event: ix://agent-ix/ix-board/M07-BeginRequested
      actor: coordinator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E051]
    - id: M07-T05
      operation: RecordProgress
      guard_mode: clause
      event: ix://agent-ix/ix-board/M07-ProgressRequested
      actor: coordinator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E052]
    - id: M07-T06
      operation: RecordWait
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E122
      actor: controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E053]
    - id: M07-T08
      operation: RecordResume
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E126
      actor: controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E054]
    - id: M07-T09
      operation: RecordWithdrawal
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E127
      actor: controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E054]
    - id: M07-T10
      operation: RecordWaitLoss
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E127
      actor: controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E054]
    - id: M07-T16B
      operation: RecordWaitRebind
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E377
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T11
      operation: Settle
      guard_mode: clause
      event: ix://agent-ix/ix-board/M07-SettlementRequested
      actor: coordinator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E055]
    - id: M07-T13A
      operation: HoldOpenedForPause
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T13B
      operation: HoldWorkingForPause
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T13C
      operation: HoldWaitingForPause
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T14A
      operation: ObserveRetirementWorking
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T14B
      operation: ObserveRetirementWaiting
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T15
      operation: OpenRetirementReconciliation
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: controller
      permitted_effects: []
      emitted_events: []
    - id: M07-T11B
      operation: SettleRetired
      guard_mode: clause
      event: ix://agent-ix/ix-board/M07-RetirementSettlementRequested
      actor: controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E055]
  guards:
    - clause: BeginReady
      evidence:
        - fact: ix://agent-ix/ix-board/E059
          authority: ix://agent-ix/ix-board/BoardCaseController
      on_unknown: wait-for-evidence
    - clause: ProgressReady
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/BoardCaseController
      on_unknown: wait-for-evidence
    - clause: WaitNeedsResume
      evidence:
        - fact: ix://agent-ix/ix-runtime/E122
          authority: ix://agent-ix/ix-runtime/M24
      on_unknown: wait-for-evidence
    - clause: ResumeMatches
      evidence:
        - fact: ix://agent-ix/ix-runtime/E126
          authority: ix://agent-ix/ix-runtime/M24
      on_unknown: wait-for-evidence
    - clause: WithdrawnWaitMatches
      evidence:
        - fact: ix://agent-ix/ix-runtime/E127
          authority: ix://agent-ix/ix-runtime/M24
      on_unknown: wait-for-evidence
    - clause: LostWaitMatches
      evidence:
        - fact: ix://agent-ix/ix-runtime/E127
          authority: ix://agent-ix/ix-runtime/M24
      on_unknown: wait-for-evidence
    - clause: ReboundWaitMatches
      evidence:
        - fact: ix://agent-ix/ix-runtime/E377
          authority: ix://agent-ix/ix-runtime/M24
      on_unknown: wait-for-evidence
    - clause: SettleNeedsEvidence
      evidence:
        - fact: ix://agent-ix/ix-board/E092
          authority: ix://agent-ix/ix-board/BoardCaseController
      on_unknown: wait-for-evidence
    - clause: ProgramPaused
      evidence:
        - fact: ix://agent-ix/ix-board/E024
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
    - clause: RetirementMatches
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
    - clause: RetirementSettlementReady
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/BoardCaseController
      on_unknown: wait-for-evidence
  clocks:
    - id: wait_lease
      authority: ix://agent-ix/ix-runtime/M24
      starts_on: ix://agent-ix/ix-runtime/E122
      expires_as: ix://agent-ix/ix-runtime/E127
      duration_rule: ix://agent-ix/ix-runtime/M24
      cancel_on: [ix://agent-ix/ix-runtime/E126]
---
# M07 · Coordinator pass

Specification draft for SWM-1567. FR-020 supplies the common operating contract. FR-1546 supplies the numbered event fields and canonical owner URIs. The owning repository's typed event definition is required to resolve each URI. Event URIs establish no provider or event-publishing authority. The empty external effect lists grant no provider actuation. Operations describe Board records and verified readback.

Decisions D-029/D-030 and cross-check X-005/X-010 govern the proposed cadence and rebind interpretations.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Opened: E050 creation
    Opened --> Working: T03 begin or T15 retirement reconciliation
    Working --> Working: T05 progress / T13B pause / T14A retirement
    Working --> Waiting: T06 qualified wait
    Waiting --> Waiting: T13C pause / T14B retirement / T16B rebound
    Waiting --> Working: T08 resume / T09 withdrawal / T10 verified loss
    Working --> Settled: T11 or T11B verified settlement
    Settled --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| beginReady | Boolean | 0..1 | |
| progressReady | Boolean | 0..1 | |
| waitNeedsResume | Boolean | 0..1 | |
| resumeMatches | Boolean | 0..1 | |
| withdrawnWaitMatches | Boolean | 0..1 | |
| lostWaitMatches | Boolean | 0..1 | |
| reboundWaitMatches | Boolean | 0..1 | |
| settleNeedsEvidence | Boolean | 0..1 | |
| programPaused | Boolean | 0..1 | |
| retirementMatches | Boolean | 0..1 | |
| retirementSettlementReady | Boolean | 0..1 | |

## Invariants

Each property is an attributed normalized guard for the exact evidence cut. True qualifies its clause. Proven false records refusal. An unavailable property remains unknown and prevents selection under FR-020, even if another potentially applicable guard is true.

### BeginReady

```filament
self.beginReady = true
```

### ProgressReady

```filament
self.progressReady = true
```

### WaitNeedsResume

```filament
self.waitNeedsResume = true
```

### ResumeMatches

```filament
self.resumeMatches = true
```

### WithdrawnWaitMatches

```filament
self.withdrawnWaitMatches = true
```

### LostWaitMatches

```filament
self.lostWaitMatches = true
```

### ReboundWaitMatches

```filament
self.reboundWaitMatches = true
```

### SettleNeedsEvidence

```filament
self.settleNeedsEvidence = true
```

### ProgramPaused

```filament
self.programPaused = true
```

### RetirementMatches

```filament
self.retirementMatches = true
```

### RetirementSettlementReady

```filament
self.retirementSettlementReady = true
```

## Operations

### Begin

Pin program, observation, qualified caller and starting obligation identities.

Pre: BeginReady

### RecordProgress

Join verified provider receipts and decisions. Retain every unresolved obligation.

Pre: ProgressReady

### RecordWait

Read back the admitted Runtime registration for this exact pass and its named coverage.

Pre: WaitNeedsResume

### RecordResume

Read back the exact original resume. Retain all unresolved obligations.

Pre: ResumeMatches

### RecordWithdrawal

Read back withdrawal of the original wait. Continue the same pass.

Pre: WithdrawnWaitMatches

### RecordWaitLoss

Record qualified termination or loss and its cause. Keep outstanding work. M14 may derive RepairWake if needed.

Pre: LostWaitMatches

### RecordWaitRebind

Replace the old generation binding only on a verified same-wait rebind with preserved coverage.

Pre: ReboundWaitMatches

### Settle

Commit and read back settlement at the fresh case revision.

Pre: SettleNeedsEvidence

### HoldOpenedForPause

Record the program hold without dropping obligations.

Pre: ProgramPaused

### HoldWorkingForPause

Keep evidence recording and qualified settlement legal.

Pre: ProgramPaused

### HoldWaitingForPause

Retain the registered wait without consuming its wake.

Pre: ProgramPaused

### ObserveRetirementWorking

Keep current obligations. M14 owns their qualified withdrawal.

Pre: RetirementMatches

### ObserveRetirementWaiting

Record retirement and require separate Runtime withdrawal of any live resume.

Pre: RetirementMatches

### OpenRetirementReconciliation

Permit close-out reconciliation of the opened pass. Grant no new work.

Pre: RetirementMatches

### SettleRetired

Use the same complete evidence and no-resume guard for retired-program settlement.

Pre: RetirementSettlementReady

## States

| State | Description |
|---|---|
| Opened | A durable pass exists for one program. Inventory and current coordinator binding remain to be pinned. |
| Working | The current pass reconciles retained obligations against its pinned program and current case revision. |
| Waiting | The pass has a recorded resume receipt. Its live authority is checked again when used. |
| Settled | Verified settlement names every disposition and the fresh proof that no resume remains. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Opened | Working | Begin | BeginReady | |
| Working | Working | RecordProgress | ProgressReady | |
| Working | Waiting | RecordWait | WaitNeedsResume | |
| Waiting | Working | RecordResume | ResumeMatches | |
| Waiting | Working | RecordWithdrawal | WithdrawnWaitMatches | |
| Waiting | Working | RecordWaitLoss | LostWaitMatches | |
| Waiting | Waiting | RecordWaitRebind | ReboundWaitMatches | |
| Working | Settled | Settle | SettleNeedsEvidence | |
| Opened | Opened | HoldOpenedForPause | ProgramPaused | |
| Working | Working | HoldWorkingForPause | ProgramPaused | |
| Waiting | Waiting | HoldWaitingForPause | ProgramPaused | |
| Working | Working | ObserveRetirementWorking | RetirementMatches | |
| Waiting | Waiting | ObserveRetirementWaiting | RetirementMatches | |
| Opened | Working | OpenRetirementReconciliation | RetirementMatches | |
| Working | Settled | SettleRetired | RetirementSettlementReady | |

## Guard evidence

| Clause | Verified predicate |
|---|---|
| BeginReady | Current Active program, current coordinator assignment and native generation, pinned revision, usable roster and plan, and a non-UNKNOWN observation containing starting obligation identities. |
| ProgressReady | Exact pass revision and current coordinator, with original effect receipts and decisions attributable to the affected obligations. |
| WaitNeedsResume | M24 readback proves the same pass and wait, current case and assignment epoch, exact native generation, named resume event, live registration and future authoritative expiry. Every remaining obligation is covered or independently discharged. |
| ResumeMatches | Exact original wait and pass, current coordinator generation and verified Runtime resume observation. When E126 acknowledges Relay transport, require `custody` matching the original claim, delivery key and accepted E376 receipt. Missing or foreign custody holds the pass. A native resume outside Relay transport qualifies through its existing exact Runtime observation. A newly usable observation is separately bound. |
| WithdrawnWaitMatches | Exact original wait and affected generation, withdrawn disposition and authoritative readback that the guarantee is gone. |
| LostWaitMatches | The same wait and old generation have authoritative lost, expired or failed disposition. Resumed termination follows E126 as its cause and must never replay T10 as a second resume. |
| ReboundWaitMatches | Qualify the original M24 E377, the same wait, case and assignment epoch, old and new generations, and fresh M24 readback of live unchanged coverage on the successor. An unapproved E377 consumer edge cannot authorize this row. |
| SettleNeedsEvidence | Current authorized caller, exact case and complete current proof for each unresolved identity, qualified staffing dispositions and a fresh M24 proof that no registered resume remains. |
| ProgramPaused | Exact program and control revision, independently verified pause. |
| RetirementMatches | Qualified current retirement for this exact program, attributable to the pinned previous program revision and retained pass. |
| RetirementSettlementReady | Current retirement proof and the full SettleNeedsEvidence boundary, including independently verified empty obligations if the pass never began. |

## Scope and evidence contract

The subject is one pass through one program's durable obligation identities, with a pinned program revision and exact case ID. M07 owns case moves. M08 supplies observations, M11 chooses due duties, M14 owns obligation disposition, M12 owns assignment and staffing facts, M24 owns waits, M30 owns Stop evaluation, and M49 owns release continuity.

The `coordinator` actor denotes the program's declared coordination capability. Verify the authorized principal and the current native binding. When the capability is exercised under an assignment, read the exact M12 assignment and match its declared role definition and revision, task kind definition and revision, and case of that kind and case revision. An unresolved or stale binding leaves dependent actions unknown. The program's independently authorized cadence and case-controller routes retain their own authority.

The coordinator pass identifies the exact route for each proposed binding. A direct authorized order is issued by M12 on the recorded case and role/task definitions and binds at issuance. It supplies no handoff offer. A separate lane-to-lane handoff uses its own verified offer identity, transfer authority and E105 evidence. Runtime's original E333 later acknowledges actual turn start on the issued Assignment and revision. An unacknowledged order remains current while the coordinator owns any M14 duty for verified overdue uptake.

A verified E050 creates Opened after atomic uniqueness comparison for the program. D-030 permits an authorized coordinator or cadence controller to request creation. A competing or exact duplicate request returns the existing nonterminal pass identity after readback, while a changed envelope is a conflict. No observation or cadence event becomes creation authority by itself.

T04, T07 and T12 record diagnostics and leave the source state unchanged when a guard is false or unknown. The result identifies the missing binding, uncovered obligation or remaining fact and its owner. E116 invalidates previous generation evidence but never transfers the pass or its wait. Only M24 can renew or end the original wait. A wait receipt can cease to be current before a terminal event arrives; the persisted Waiting state then grants no live-resume authority. A stale revision, distinct generation or unresolved provider effect cannot change state. Reconciliation uses the original intent and exact provider outcome under FR-020. T14 never closes an M14 obligation itself. T15 requires later T11B with complete evidence, giving retirement no direct path to Settled.

Read the current M24 registration and its exact deadline on every decision that depends on a live wait. Retain the original E122, wait and lease deadline as provenance. A qualified renewal changes the effective expiry only through the current M24 record for that same wait and lease. Rebind preserves the effective lease deadline and the original delivery-to-resume deadline where armed. If delivery custody has been claimed, preserve the original claim, delivery key and receipt when already present. Elapsed or unreadable time suppresses a live guarantee until M24 supplies a qualified result. Board projects the Runtime clock and never issues its own wait timeout. These reads add no direct E123 or E377 subscription.

| Fact | Candidate payload fields and binding |
|---|---|
| E024, E025 | Program owner supplies revision and action, or final_revision and disposition. Bind the current program to the earlier pass. |
| E050, E051 | Pass creation records pass, program_revision and initial_obligations. Begin records pass, identity and observation. |
| E052, E053 | Progress records pass, actions, decisions and remaining_obligations. Pass wait receipt records pass, wait and covered_obligations, with original E122 as exact causal evidence. |
| E054, E055 | Resume records pass, wait_termination and current_observation. Settlement records pass, completion_proof and revision. Both use the Board case authority. |
| E059, E092 | The report carries verdict, reasons, actions, holds and layer. The M14 receipt carries condition and disposition in resolved, withdrawn or superseded. Neither settles M07 alone. |
| E006, E009 | Exact intent, provider receipt and observed result, or verified outcome and provider evidence. A merely attempted effect cannot prove progress. |
| E116, E122 | E116 previous_binding and current_binding identify generation invalidation. E122 wait, session_generation, coverage and expires_at identify exact Runtime admission. A tentative wait request is not a receipt. |
| E126, E127, E377 | E126 carries wait, session, case, resume_observation and conditional `custody:WakeCustodyBinding?`. For Relay transport, verify the original claim, delivery key and accepted E376 receipt through M24's exact readback. E127 carries wait when created, request and disposition. E377 carries wait, previous_generation, current_generation and exact custody. Rebound retains the original wait and any committed custody. E126 supplies independent proof of resume. |
| E243, E244 | In M57 the job owner declares the schedule through E243 and the scheduler issues E244 with the exact job, due_at, period and deadline. A qualified program check occurrence can request a fresh M08 observation even before the first pass exists. M07 still requires independently authorized E050 creation. Neither schedule event is an M07 clock binding or move input. |
| Command request drafts | Begin, progress, settlement and retirement settlement carry pass, case_revision, program, program_revision, actor, session_generation for the coordinator, original attempt and evidence_references. Progress cites receipts and decisions. Settlement names all obligation identities and exact M24 readback. The draft names are local and require owner acceptance before use. |

## Clocks and proposed decisions

| Scope | Owner and proposed rule |
|---|---|
| Program check cadence | M57 owns configuration, the scheduler clock and its scope-bound E244. Its declaration and program revision determine the schedule independently of any pass ID, E050 or current pass state. Preserve the established 30-minute check-in where configured (FR-054-AC-9). A qualified due occurrence can request M08 without opening a pass. |
| Wait lease | Runtime M24 owns the registration, renewal and deadline. Read the same lease and current expiry from M24 while retaining the original E122 deadline. E127 with disposition expired records the Runtime result. A qualified M24 rebind replaces the exact old generation's registration and preserves deadlines and any committed custody. |
| Opened without binding | D-029 adds no coordinator-pass timeout. M08's next scheduled observation names the missing binding; M14 may expose RestoreRoleAuthority if qualified. |
| Retirement | The same terminal proof applies to Opened and Working. Neither a retired program nor an unavailable obligation list establishes settled state. |

## Invariants and row qualification

One program has at most one nonterminal pass. A report alone cannot move the pass. A wait records a live guarantee at entry; later expiry or uncertainty suppresses live-wait authority until recovery. Terminal settlement cannot retain an open obligation or a live resume, and an absent source fact never drops an obligation. A qualified E126/E127 safely updates the local case even if fresh M08 acquisition fails. Publish E054 only when its required current-observation reference can be bound to the original move; meanwhile record pending publication and preserve the custody state. Approve an alternate E054 gap representation in FR-1546 before using it.

| Rows | Positive fixture and refusal counterpart |
|---|---|
| T01/T02 creation | Create once with verified scope. Replay and competing requests retain the original case; stale scope cannot create another. |
| T03/T04 | Current bind and usable pin reach Working; stale generation or unreadable current program stays Opened. |
| T05 | Verified receipt updates exactly its obligation. Missing or mismatched receipt preserves it. |
| T06/T07 | Every remaining obligation is covered or discharged and exact live registration exists; uncovered, expired, missing and wrong-generation guarantees refuse. |
| T08 | Exact original E126 resumes Working. When it acknowledges Relay transport, require the original claim, delivery key and accepted E376 receipt. A missing or foreign transport lineage holds Waiting. Replay or a different wait cannot consume another. |
| T09/T10 | Verified end or withdrawal resumes the same pass. A delivered request, unknown expiration or missing exact ID keeps the wait facts unresolved. |
| T11/T12/T11B | Complete settlement and no live resume lead to Settled; an unverified, open or forgotten obligation, active resume, wrong owner or incomplete coverage prevents either settlement row. |
| T13A–C, T14A–B | Current pause/retirement overlays preserve case identity and every retained obligation; stale facts have no move. |
| T15 | Opened retirement enters reconciliation and never directly settles. |
| T16/T16B | Generation replacement invalidates old evidence. A verified same-wait and same-epoch rebound with current live coverage preserves the wait, deadlines and original committed claim, key and receipt. A stale or foreign receipt grants no live guarantee. Rebound supplies no E126 resume. |
| M57 cadence boundary | An authoritative E244 for the configured check job may request M08 when no pass has opened. The same occurrence cannot create a pass or advance an existing one. An unqualified due occurrence requests no observation. |

The FSL proof cases exhaust three-valued binding, coverage, staffing, two obligation facts, no-resume and retirement (2,187 combinations). It then checks normal and retired settlement, refusal paths and the named state witnesses. Transport readback, exclusive creation, program pause overlays and obligation joins are contract tests to implement on their owning boundaries, not claimed by the finite proof.

## Reachability and implementation mapping

E050 creates Opened. T03 or T15 reaches Working. T06 reaches Waiting, and T08–T10 return to Working. T11/T11B reach Settled only on complete evidence. A qualified T16B preserves Waiting. The adjacent bounded FSL model checks dependent settlement facts, refusal under unknown or unaccounted obligations and live resumes, and witnesses entry to every state. It abstracts independently verified evidence and provider readbacks as inputs.

Keep the four states and the five coordinator move families. Bind the Runtime startup record to T03. Replace the old coordinator_state_for_result mapping and duplicated completion_hold, coordinator_open_obligation and require_completion_with_halt_evidence after M30 consumes qualified settlement. Retain command and provider-receipt adapters. M08 remains diagnostic. M49 retains unfinished cleanup custody and cannot infer discharge from a finished check.

## Did I fully develop this?

The draft gives each state a route, preserves every obligation identity and checks the bounded settlement gate. The proposed command facts, E377 consumer edge, provider codec approvals and independent review are still open.
