---
id: M57
title: "Cadence and scheduled execution"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E244
    type: raises
  - target: ix://agent-ix/ix-board/E245
    type: raises
  - target: ix://agent-ix/ix-board/E460
    type: raises
  - target: ix://agent-ix/ix-board/E248
    type: raises
  - target: ix://agent-ix/ix-board/E246
    type: raises
  - target: ix://agent-ix/ix-board/E462
    type: raises
  - target: ix://agent-ix/ix-board/E247
    type: raises
  - target: ix://agent-ix/ix-board/E461
    type: raises
---
# M57. Cadence and scheduled execution

New SPEC for SWM-1616. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- **Owner:** ix-board cadence for Board jobs; each other service owner for its own scheduled jobs.
- **Subject:** one declared scheduled operation (job ID, owner, schedule revision) and, inside it, one run (run ID, period).
- **Spec home:** `ix-board/spec/machines/cadence/` holds the machine. ix-build, ix-relay and ix-display each hold a job declaration list that uses this machine; they do not redefine it.
- **Initial state:** Scheduled.
- **Terminal states:** Succeeded, Failed, Deferred for one run. Disabled ends the schedule.

The ten T3 states describe two records that move together. This is a reading of T3, not a change:

- Schedule record: Scheduled, NotDue, Due, Overdue, Disabled.
- Run record: Claimed, Running, Succeeded, Failed, Deferred.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Scheduled: E243
    Scheduled --> Due: E244
    NotDue --> Due: E244
    Due --> Claimed: E245
    Due --> Deferred: E460
    Due --> Overdue: E248
    Overdue --> Claimed: E245
    Overdue --> Due: E244 next period
    Claimed --> Running: E246
    Claimed --> Due: E462
    Running --> Succeeded: E247 ok
    Running --> Failed: E247 failed / E462
    Succeeded --> NotDue
    Failed --> Due: retries remain
    Failed --> NotDue: no retries
    Deferred --> Due: E244 at retry time
    Scheduled --> Disabled: E461
    NotDue --> Disabled: E461
    Due --> Disabled: E461
    Overdue --> Disabled: E461
    Disabled --> Scheduled: E461
    Disabled --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M57-T01 | (none) | E243 `schedule.declared` | Job owner | G1, G2 | Scheduled | Write the schedule record | none |
| M57-T02 | (none) | E243 | Job owner | G1 or G2 false | (none) | None. Typed refusal `invalid_declaration` or `duplicate_job` | none |
| M57-T03 | Scheduled, NotDue, Disabled | E243 with a higher schedule revision | Job owner | G1, G2 | same state | Replace the schedule; a run in progress keeps the revision it started under | none |
| M57-T04 | Scheduled, NotDue | E244 `schedule.due` | Scheduler | G3 | Due | Record the period | E244 |
| M57-T05 | Scheduled, NotDue | E244 | Scheduler | G3 unknown | same state | None. Typed result `evidence_unknown` naming the unreadable receipt store | E464 (degraded, cause `schedule_evidence`) |
| M57-T06 | Due | E245 `schedule.claimed` | Scheduler | G4 | Claimed | Create the run record with its claim | E245 |
| M57-T07 | Due, Claimed, Running | E245 from a second claimant | Scheduler | G4 false | same state | None. Typed refusal `already_claimed` | none |
| M57-T08 | Due | E460 `schedule.deferred` | Scheduler | G5 | Deferred | Record reason and retry time | E460 |
| M57-T09 | Deferred | E244 at the retry time | Scheduler | G3 | Due | Record the same period again | E244 |
| M57-T10 | Due | E248 `schedule.overdue` | Scheduler clock | G6 | Overdue | None | E248 (to M14 and M58) |
| M57-T11 | Overdue | E245 | Scheduler | G4 | Claimed | Create the run; mark it late | E245 |
| M57-T12 | Overdue | E244 for the next period | Scheduler | G3 | Due | Record the missed period as missed. No backfill unless the declaration asks for one | E244 |
| M57-T13 | Claimed | E246 `schedule.started` | Scheduled worker | G7 | Running | Record the execution identity | E246 |
| M57-T14 | Claimed | E462 `schedule.run_lost` | Scheduler clock | G8 | Due | Release the claim | E462 |
| M57-T15 | Running | E247 `schedule.finished`, result ok | Scheduled worker | G7, G9 | Succeeded; schedule to NotDue | Record the completion receipt; compute the next due time | E247 |
| M57-T16 | Running | E247, result ok, receipt missing | Scheduled worker | G9 false | Failed | Record `no_completion_receipt` | E247 |
| M57-T17 | Running | E247, result failed | Scheduled worker | G7 | Failed; schedule to Due if G10, else NotDue | Record the failure evidence | E247 |
| M57-T18 | Running | E462 | Scheduler clock | G8 | Failed (cause `lost`); schedule as in T17 | Release the claim only when the worker is proven gone | E462 |
| M57-T19 | Running | E462 | Scheduler clock | G8 unknown | Running | None. The run is reported as suspect | E464 (degraded, cause `run_custody_unknown`) |
| M57-T20 | Running | E246 or E247 repeated, same run | Scheduled worker | none | same state | None (deduplicated by event ID) | none |
| M57-T21 | Running, Claimed | E246 or E247 for a different run ID or old claim | Scheduled worker | G7 false | same state | None. Typed refusal `stale_run` | none |
| M57-T22 | Failed (schedule Due) | E248 | Scheduler clock | G6 | Overdue | None | E248 |
| M57-T23 | Scheduled, NotDue, Due, Overdue, Deferred | E461 `schedule.control_changed` (disabled) | Job owner | G11 | Disabled | Stop issuing due events. A Claimed or Running run finishes and its receipt is recorded | E461 |
| M57-T24 | Disabled | E461 (enabled) | Job owner | G11 | Scheduled | Recompute the next due time from the last receipt | E461 |
| M57-T25 | any | E461 from an actor that is not the owner | anyone | G11 false | same state | None. Typed refusal `not_owner` | none |
| M57-T26 | any, after a scheduler restart | E244 recomputed from the stored record | Scheduler | G3 | as T04, T09 or T12 | The scheduler never keeps due state only in memory | E244 |

| M57-T27 | Claimed, Running | E461 disabled | Job owner | G11 | same state | Disable schedule record; retain current run claim until a completion receipt or supervisor-proven loss | E461 |
| M57-T28 | any | E247 repeated | Scheduler | exact run/claim/receipt identity and payload match | same state | Return recorded receipt; no extra next-period creation | none |
| M57-T29 | any | E243 stale revision | Job owner | expected schedule revision differs | same state | Refuse update and preserve current declaration and live run terms | none |

| M57-T30 | Succeeded | internal same commit | Scheduler | completion receipt committed | NotDue | Close run record and advance schedule; preserve receipt | none |
| M57-T31 | Failed | internal same commit | Scheduler | G10 true -> Due; G10 false or unknown -> NotDue | Due or NotDue | Retain failed run; retry only with declared allowance | none |

## Guards

| Guard | True when | Evidence and authority | When the evidence is unknown |
|---|---|---|---|
| G1 declared owner | The job names one owner role and one host or host set | The declaration; the owner's program record (Board) | Refuse the declaration |
| G2 valid schedule | Interval or clock times parse, deadline and execution bound are set, the completion receipt kind is named, the job ID is unique | The declaration file of the owning repository | Refuse the declaration |
| G3 due | The declared interval since the last recorded receipt has elapsed, or the declared clock time has passed | The run receipts in the schedule store; time supplied as evidence | No move (T05) |
| G4 exclusive claim | No other live claim exists for the job and period | Atomic write in the schedule store | Refuse the claim |
| G5 declared deferral | The reason is one the declaration permits: provider backoff (E235), queue held (E212), host unavailable (E215) | The named event | No deferral; the job stays Due and can go Overdue |
| G6 deadline passed | The declared deadline for the period passed with no success receipt | Schedule store; time as evidence | No move |
| G7 run matches | The event's run ID and claim match the current run | Run record | Refuse (T21) |
| G8 run proven lost | The execution bound passed and the supervisor reports the worker gone | The service supervisor (M58), unit state | Stay Running, report suspect (T19) |
| G9 completion receipt | The service-specific receipt the declaration names exists | The receipt's owner (see the register below) | Treated as missing (T16) |
| G10 retries remain | The declaration allows another attempt in this period | Declaration; run count | No retry |
| G11 authorized owner | The actor is the declared owner or the owner (Peter) | Declaration; authenticated caller | Refuse |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Interval or clock time | Scheduler of the owning service | E244 `schedule.due` |
| Period deadline | Same scheduler | E248 `schedule.overdue` |
| Claim-to-start bound | Same scheduler | E462 `schedule.run_lost` (claim only) |
| Execution bound | Same scheduler | E462, only together with G8 evidence |
| Deferral retry time | Same scheduler | E244 |

An elapsed clock never records that the job's work happened or failed for a reason; only E247 with a receipt does.

## Behavioral invariants

1. One job has at most one live claim.
2. Succeeded always carries the receipt the declaration names.
3. A missed period is recorded as missed; it is never silently merged into the next run.
4. Every job has one owner. An overdue job with no owner cannot exist, because G1 refuses the declaration.
5. Due state survives a scheduler restart.
6. A run is never recorded as failed from silence alone while its worker may still be running.

## Register of scheduled jobs

Only Board jobs and Board-owned producers. Other service owners maintain their own declarations. Timed jobs use M57; long-running services use M58 and appear here so one register covers both. "Unit" as schedule source means a systemd or launchd unit; who installs units is out of scope (install). Receipts marked "to define" do not exist today.

| Job or service | Tool and owner | Hosts seen | Kind | Schedule source | Completion receipt | State in audit 04 |
|---|---|---|---|---|---|---|
| ix-board cadence runner | ix-board; Board lead | titan, Mac (4 units) | timer | Unit | One E247 per cadence job it ran | running |
| Cadence job: hygiene (clean idle build output) | ix-board; coordinator of the program | every program host | job inside cadence | `cadence.json` | Hygiene report with freed bytes | not reported |
| Cadence job: retro | ix-board and dev-team; retro session | program host | job inside cadence | `cadence.json` | Retro output record (M67) | not reported |
| Cadence job: department health | same | program host | job inside cadence | `cadence.json` | Scorecard record (M67) | not reported |
| Coordinator duties: wake, triage, morning report, evening report | ix-board schedule; coordinator | coordinator host | declared obligation (M68) started by cadence | M68 Board duty register | `schedule record` entry | recorded by hand |
| Plan controllers | ix-board; Board lead | titan | timer | Unit | Controller pass receipt (observation ID and moves) | running |
| Trace extraction `ix-board-trace-extract@<program>` | ix-board; Board lead | titan | timer | Unit | Extract receipt with coverage | **failed (FPC)** |
| Saturation collector | ix-board; Board lead | Mac | timer | Unit | E260 `measurement.collected` | **exit 1** |
| ix-team-exporter | ix-board; Board lead | titan, Mac | service | Unit | E261 per publication period | running |

The owner column gives the role that must be named in the declaration; which person or lane holds that role is a program setting, not part of this design.

## Existing code

| Existing code | Disposition |
|---|---|
| ix-board `cadence.rs` `DueState` NotDue, Due, Overdue (code-only machine, audit 02) | Kept as the schedule-record states. Claimed, Running, Succeeded, Failed, Deferred, Disabled are added; run ownership (claim) is new |
| ix-board `cadence due` and `cadence run <job>` | Kept as the commands that produce E244, E245, E246, E247 |
| ix-board `schedule record` | Kept as the receipt write for coordinator duties (M68) |
| Timers and services of ix-build, ix-relay, ix-display, exporters (audit 04: no design, NONE) | Each gets a declaration row; no new scheduler code is implied by this design |

Implemented transitions the audit lists: NotDue to Due and Due to Overdue by interval. Both kept (T04, T10).

## Checks

- Reachable: Scheduled (T01); Due (T04); Claimed (T06); Running (T13); Succeeded (T15); Failed (T17); NotDue (T15); Overdue (T10); Deferred (T08); Disabled (T23).
- Exits: Scheduled T04, T23. NotDue T04, T23. Due T06, T08, T10, T23. Overdue T11, T12, T23. Deferred T09, T23. Claimed T13, T14. Running T15 to T18. Failed and Succeeded return the schedule to Due or NotDue. Disabled T24.
- T3 events E243 to E248: all used.
- Catalogue additions: E460, E461, E462.

## Changes to T3's register

None to states. E460 to E462 added because T3 names Deferred and Disabled and a lost run but lists no event that produces them.



## Authority dispositions

D087: latest period only unless a revisioned job declaration explicitly requests backfill. D088: ix-observatory has no Board job. D089: the Board register below is normative; no KB table is loaded. This artifact specifies Board jobs and the shared cadence contract only; build, relay and display owners supply their own declarations. No remote unit or host installation is authorized.

## Input and output closure

Catalogue events named in rows: E243, E244, E245, E246, E247, E248, E460, E461, E462, E464. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

Actors are the Actor cells. “Any” permits a refusal, exact duplicate receipt or inert late evidence only. It grants no new effect authority.

## Revision, cancellation and recovery contract

Every selected row evaluates against one immutable evidence cut, verifies its actor and required receipts, and commits against expected subject revision, event identity and claim generation atomically. Exactly matching duplicates return the recorded outcome with no new effect; differing content at one identity is conflict evidence. A stale/concurrent claimant is refused and reloads committed facts before bounded retry. Unknown mandatory evidence blocks the affected row, names the missing fact and its authority, and never becomes true because time passed.

Cancellation follows the named row and releases only proven unspent reservations. Dispatched work remains uncertain until reconciled. Restart reconstructs from committed journal, claims and receipts and uses the interruption rows; it cannot recreate an irreversible effect from a lost acknowledgement. No compensation deletes history.

Clock values are the sourced values above and in [EVIDENCE-OPERATIONS](../contracts/EVIDENCE-OPERATIONS.md). An unresolved parameter is not armed and blocks the row requiring it. Expiry produces only its named event and proves no unrelated external fact. Pending OWNER recommendations are not approved defaults.

## Neighboring contracts and process

```mermaid
flowchart LR
    Producer[Named producer] --> Cut[Immutable evidence cut]
    Cut --> Row[Guard and actor selection]
    Row --> Commit[Revision checked commit]
    Commit --> Receipt[Recorded receipt and next owner]
```

M50 transports source work; M51 owns cache generations; M52/M53 own admission/accounting; M54 owns interval coverage; M55 owns journal identity/replay; M56 owns immutable publication; M57 owns schedule claims; M68 owns duty acceptance. M31 alone owns protected provider effects, M32 divergence. M63/M64/M66 provide evidence and never infer process approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_key | String | 1..1 | |
| subject_revision | Integer | 1..1 | min: 0 |
| expected_revision | Integer | 1..1 | min: 0 |
| current_state | String | 1..1 | |
| entered_state_at | Timestamp | 1..1 | |
| evidence_cut | Timestamp | 1..1 | |
| model_revision | String | 1..1 | |
| authority_reference | String | 1..1 | |
| job | String | 0..1 |  |
| schedule_revision | Integer | 0..1 | min: 0 |
| schedule_state | String | 0..1 |  |
| source_run | String | 0..1 |  |
| run_state | String | 0..1 |  |
| period | String | 0..1 |  |
| claim | String | 0..1 |  |
| claim_generation | Integer | 0..1 | min: 0 |
| due_at | Timestamp | 0..1 |  |
| run_deadline | Timestamp | 0..1 |  |
| completion_receipt_kind | String | 0..1 |  |
| completion_receipt | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M57_T01

Event: E243 `schedule.declared`. Actor: Job owner. Guard: G1, G2; exact evidence and authority are in Guards and Authority dispositions. Effects: Write the schedule record. Emitted: none.

Pre: RevisionMatches

### M57_T02

Event: E243. Actor: Job owner. Guard: G1 or G2 false; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Typed refusal `invalid_declaration` or `duplicate_job`. Emitted: none.

Pre: RevisionMatches

### M57_T03

Event: E243 with a higher schedule revision. Actor: Job owner. Guard: G1, G2; exact evidence and authority are in Guards and Authority dispositions. Effects: Replace the schedule; a run in progress keeps the revision it started under. Emitted: none.

Pre: RevisionMatches

### M57_T04

Event: E244 `schedule.due`. Actor: Scheduler. Guard: G3; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the period. Emitted: E244.

Pre: RevisionMatches

### M57_T05

Event: E244. Actor: Scheduler. Guard: G3 unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Typed result `evidence_unknown` naming the unreadable receipt store. Emitted: E464 (degraded, cause `schedule_evidence`).

Pre: RevisionMatches

### M57_T06

Event: E245 `schedule.claimed`. Actor: Scheduler. Guard: G4; exact evidence and authority are in Guards and Authority dispositions. Effects: Create the run record with its claim. Emitted: E245.

Pre: RevisionMatches

### M57_T07

Event: E245 from a second claimant. Actor: Scheduler. Guard: G4 false; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Typed refusal `already_claimed`. Emitted: none.

Pre: RevisionMatches

### M57_T08

Event: E460 `schedule.deferred`. Actor: Scheduler. Guard: G5; exact evidence and authority are in Guards and Authority dispositions. Effects: Record reason and retry time. Emitted: E460.

Pre: RevisionMatches

### M57_T09

Event: E244 at the retry time. Actor: Scheduler. Guard: G3; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the same period again. Emitted: E244.

Pre: RevisionMatches

### M57_T10

Event: E248 `schedule.overdue`. Actor: Scheduler clock. Guard: G6; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: E248 (to M14 and M58).

Pre: RevisionMatches

### M57_T11

Event: E245. Actor: Scheduler. Guard: G4; exact evidence and authority are in Guards and Authority dispositions. Effects: Create the run; mark it late. Emitted: E245.

Pre: RevisionMatches

### M57_T12

Event: E244 for the next period. Actor: Scheduler. Guard: G3; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the missed period as missed. No backfill unless the declaration asks for one. Emitted: E244.

Pre: RevisionMatches

### M57_T13

Event: E246 `schedule.started`. Actor: Scheduled worker. Guard: G7; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the execution identity. Emitted: E246.

Pre: RevisionMatches

### M57_T14

Event: E462 `schedule.run_lost`. Actor: Scheduler clock. Guard: G8; exact evidence and authority are in Guards and Authority dispositions. Effects: Release the claim. Emitted: E462.

Pre: RevisionMatches

### M57_T15

Event: E247 `schedule.finished`, result ok. Actor: Scheduled worker. Guard: G7, G9; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the completion receipt; compute the next due time. Emitted: E247.

Pre: RevisionMatches

### M57_T16

Event: E247, result ok, receipt missing. Actor: Scheduled worker. Guard: G9 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Record `no_completion_receipt`. Emitted: E247.

Pre: RevisionMatches

### M57_T17

Event: E247, result failed. Actor: Scheduled worker. Guard: G7; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the failure evidence. Emitted: E247.

Pre: RevisionMatches

### M57_T18

Event: E462. Actor: Scheduler clock. Guard: G8; exact evidence and authority are in Guards and Authority dispositions. Effects: Release the claim only when the worker is proven gone. Emitted: E462.

Pre: RevisionMatches

### M57_T19

Event: E462. Actor: Scheduler clock. Guard: G8 unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: None. The run is reported as suspect. Emitted: E464 (degraded, cause `run_custody_unknown`).

Pre: RevisionMatches

### M57_T20

Event: E246 or E247 repeated, same run. Actor: Scheduled worker. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: None (deduplicated by event ID). Emitted: none.

Pre: RevisionMatches

### M57_T21

Event: E246 or E247 for a different run ID or old claim. Actor: Scheduled worker. Guard: G7 false; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Typed refusal `stale_run`. Emitted: none.

Pre: RevisionMatches

### M57_T22

Event: E248. Actor: Scheduler clock. Guard: G6; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: E248.

Pre: RevisionMatches

### M57_T23

Event: E461 `schedule.control_changed` (disabled). Actor: Job owner. Guard: G11; exact evidence and authority are in Guards and Authority dispositions. Effects: Stop issuing due events. A Claimed or Running run finishes and its receipt is recorded. Emitted: E461.

Pre: RevisionMatches

### M57_T24

Event: E461 (enabled). Actor: Job owner. Guard: G11; exact evidence and authority are in Guards and Authority dispositions. Effects: Recompute the next due time from the last receipt. Emitted: E461.

Pre: RevisionMatches

### M57_T25

Event: E461 from an actor that is not the owner. Actor: anyone. Guard: G11 false; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Typed refusal `not_owner`. Emitted: none.

Pre: RevisionMatches

### M57_T26

Event: E244 recomputed from the stored record. Actor: Scheduler. Guard: G3; exact evidence and authority are in Guards and Authority dispositions. Effects: The scheduler never keeps due state only in memory. Emitted: E244.

Pre: RevisionMatches

### M57_T27

Event: E461 disabled. Actor: Job owner. Guard: G11; exact evidence and authority are in Guards and Authority dispositions. Effects: Disable schedule record; retain current run claim until a completion receipt or supervisor-proven loss. Emitted: E461.

Pre: RevisionMatches

### M57_T28

Event: E247 repeated. Actor: Scheduler. Guard: exact run/claim/receipt identity and payload match; exact evidence and authority are in Guards and Authority dispositions. Effects: Return recorded receipt; no extra next-period creation. Emitted: none.

Pre: RevisionMatches

### M57_T29

Event: E243 stale revision. Actor: Job owner. Guard: expected schedule revision differs; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse update and preserve current declaration and live run terms. Emitted: none.

Pre: RevisionMatches

### M57_T30

Internal schedule projection in the same completion commit: Succeeded run remains history; schedule becomes NotDue.

Pre: RevisionMatches

### M57_T31

Internal schedule projection in the same failed-run commit: G10 true chooses Due; false or unknown chooses NotDue. No new run without a new M57 claim.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Scheduled | Initial. Meaning and obligations defined by Transition decisions. |
| Due | Meaning and obligations defined by Transition decisions. |
| NotDue | Meaning and obligations defined by Transition decisions. |
| Claimed | Meaning and obligations defined by Transition decisions. |
| Deferred | Meaning and obligations defined by Transition decisions. |
| Overdue | Meaning and obligations defined by Transition decisions. |
| Running | Meaning and obligations defined by Transition decisions. |
| Succeeded | Meaning and obligations defined by Transition decisions. |
| Failed | Meaning and obligations defined by Transition decisions. |
| Disabled | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Scheduled | Scheduled | M57_T01 | RevisionMatches | |
| Scheduled | Scheduled | M57_T03 | RevisionMatches | |
| NotDue | NotDue | M57_T03 | RevisionMatches | |
| Disabled | Disabled | M57_T03 | RevisionMatches | |
| Scheduled | Due | M57_T04 | RevisionMatches | |
| NotDue | Due | M57_T04 | RevisionMatches | |
| Scheduled | Scheduled | M57_T05 | RevisionMatches | |
| NotDue | NotDue | M57_T05 | RevisionMatches | |
| Due | Claimed | M57_T06 | RevisionMatches | |
| Due | Due | M57_T07 | RevisionMatches | |
| Claimed | Claimed | M57_T07 | RevisionMatches | |
| Running | Running | M57_T07 | RevisionMatches | |
| Due | Deferred | M57_T08 | RevisionMatches | |
| Deferred | Due | M57_T09 | RevisionMatches | |
| Due | Overdue | M57_T10 | RevisionMatches | |
| Overdue | Claimed | M57_T11 | RevisionMatches | |
| Overdue | Due | M57_T12 | RevisionMatches | |
| Claimed | Running | M57_T13 | RevisionMatches | |
| Claimed | Due | M57_T14 | RevisionMatches | |
| Running | Failed | M57_T16 | RevisionMatches | |
| Running | Running | M57_T19 | RevisionMatches | |
| Running | Running | M57_T20 | RevisionMatches | |
| Claimed | Claimed | M57_T21 | RevisionMatches | |
| Running | Running | M57_T21 | RevisionMatches | |
| Due | Overdue | M57_T22 | RevisionMatches | |
| Failed | Overdue | M57_T22 | RevisionMatches | |
| Scheduled | Disabled | M57_T23 | RevisionMatches | |
| Due | Disabled | M57_T23 | RevisionMatches | |
| NotDue | Disabled | M57_T23 | RevisionMatches | |
| Deferred | Disabled | M57_T23 | RevisionMatches | |
| Overdue | Disabled | M57_T23 | RevisionMatches | |
| Disabled | Scheduled | M57_T24 | RevisionMatches | |
| Scheduled | Scheduled | M57_T25 | RevisionMatches | |
| Due | Due | M57_T25 | RevisionMatches | |
| NotDue | NotDue | M57_T25 | RevisionMatches | |
| Claimed | Claimed | M57_T25 | RevisionMatches | |
| Deferred | Deferred | M57_T25 | RevisionMatches | |
| Overdue | Overdue | M57_T25 | RevisionMatches | |
| Running | Running | M57_T25 | RevisionMatches | |
| Succeeded | Succeeded | M57_T25 | RevisionMatches | |
| Failed | Failed | M57_T25 | RevisionMatches | |
| Disabled | Disabled | M57_T25 | RevisionMatches | |
| Claimed | Claimed | M57_T27 | RevisionMatches | |
| Running | Running | M57_T27 | RevisionMatches | |
| Scheduled | Scheduled | M57_T28 | RevisionMatches | |
| Due | Due | M57_T28 | RevisionMatches | |
| NotDue | NotDue | M57_T28 | RevisionMatches | |
| Claimed | Claimed | M57_T28 | RevisionMatches | |
| Deferred | Deferred | M57_T28 | RevisionMatches | |
| Overdue | Overdue | M57_T28 | RevisionMatches | |
| Running | Running | M57_T28 | RevisionMatches | |
| Succeeded | Succeeded | M57_T28 | RevisionMatches | |
| Failed | Failed | M57_T28 | RevisionMatches | |
| Disabled | Disabled | M57_T28 | RevisionMatches | |
| Scheduled | Scheduled | M57_T29 | RevisionMatches | |
| Due | Due | M57_T29 | RevisionMatches | |
| NotDue | NotDue | M57_T29 | RevisionMatches | |
| Claimed | Claimed | M57_T29 | RevisionMatches | |
| Deferred | Deferred | M57_T29 | RevisionMatches | |
| Overdue | Overdue | M57_T29 | RevisionMatches | |
| Running | Running | M57_T29 | RevisionMatches | |
| Succeeded | Succeeded | M57_T29 | RevisionMatches | |
| Failed | Failed | M57_T29 | RevisionMatches | |
| Disabled | Disabled | M57_T29 | RevisionMatches | |
| Running | Succeeded | M57_T15 | RevisionMatches | |
| Running | Failed | M57_T17 | RevisionMatches | |
| Running | Failed | M57_T18 | RevisionMatches | |
| Scheduled | Due | M57_T26 | RevisionMatches | |
| NotDue | Due | M57_T26 | RevisionMatches | |
| Deferred | Due | M57_T26 | RevisionMatches | |
| Overdue | Due | M57_T26 | RevisionMatches | |
| Succeeded | NotDue | M57_T30 | RevisionMatches | |
| Failed | Due | M57_T31 | RevisionMatches | |
| Failed | NotDue | M57_T31 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 31 decision rows, 10 states and 74 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
