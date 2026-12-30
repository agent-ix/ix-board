---
id: M56
title: "Observation publication"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E222
    type: raises
  - target: ix://agent-ix/ix-board/E446
    type: raises
  - target: ix://agent-ix/ix-board/E242
    type: raises
  - target: ix://agent-ix/ix-board/E447
    type: raises
---
# M56. Observation publication

New SPEC for SWM-1566. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board observation store. **Subject:** one immutable check or shared observation, identified by observation ID (identity 28). **Spec home:** `ix-board/spec/machines/observation-publication/`. **Initial:** Open. **Terminal:** Published, OlderThanCurrent, Failed.

This is the storage side of M08: M08 decides the verdict, M56 decides what is recorded and which observation owns the "current" slot.

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Collecting: E057
    Open --> Failed: E447
    Collecting --> Sealed: E058
    Collecting --> Failed: E447
    Sealed --> Evaluated: E059
    Sealed --> Failed: E447
    Evaluated --> Returned: E446
    Returned --> Published: E242 published
    Returned --> OlderThanCurrent: E242 older
    Returned --> Failed: E447
    Published --> [*]
    OlderThanCurrent --> [*]
    Failed --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M56-T01 | (none) | E056 `check.requested` | Coordinator, Stop hook or cadence | no compatible observation is Open or Collecting | Open | Allocate observation ID; record requester, program revision, deadline | none |
| M56-T02 | Open, Collecting | E056 from another caller | same | G56.1 | unchanged | The caller joins and will receive the same result (T08) | none |
| M56-T03 | Open | E057 `check.observation_started` | Board collector | run budget granted | Collecting | Start M50 readings under one `RunContext` | E222 per reading |
| M56-T04 | Collecting | E223 to E229 from its M50 readings | Source layer | none | Collecting | Attach each `Reading` with its coverage; a failed reading is attached as a named gap | none |
| M56-T05 | Collecting | E058 `check.observation_sealed` | Board collector | G56.2 | Sealed | Freeze the evidence cut; the record is immutable from here | E058 |
| M56-T06 | Collecting | E240, E230 arriving after the cut time | Journal, cache | none | Collecting | Not included; they belong to the next observation | none |
| M56-T07 | Sealed | E059 `check.evaluated` | Board evaluator (M08) | evaluated against the sealed cut only | Evaluated | Store verdict, reasons, actions, holds, lowest unfinished layer | E059 |
| M56-T08 | Evaluated | E446 `observation.returned` | Observation store | none | Returned | Return the result to the requester and every joined caller | E446 |
| M56-T09 | Returned | E242 `observation.publication_decided` | Observation store | G56.3 (no observation with a later cut owns the current slot) | Published | One transaction: write the observation and move the "current" pointer | E242 (published) |
| M56-T10 | Returned | E242 | Observation store | G56.3 false | OlderThanCurrent | Write the observation as history; the current pointer does not move; the result stays valid for its requester | E242 (older) |
| M56-T11 | Open, Collecting, Sealed | E447 `observation.failed` | Observation supervisor | G56.4 false (deadline, including supervision and publication reserve, passed) | Failed | Reap collectors; record what was collected and the cause; no verdict | E447 |
| M56-T12 | Returned | E447 | Observation store | store write failed | Failed | The caller has its result; nothing is published; the current pointer is untouched | E447 |
| M56-T13 | any terminal | E056 naming the same observation ID | any | duplicate | unchanged | Return the stored record | none |
| M56-T14 | Open, Collecting | requester process ended | Observation supervisor | no joined caller remains | Failed | as T11 | E447 |

A source that is unavailable for the whole program is not Failed: the observation seals with that gap and M08 returns UNKNOWN (T3 7.5).

| M56-T15 | Evaluated | E447 interrupted | Observation supervisor | no return/publication receipt committed | Failed | Preserve sealed evidence as history; retry return/publication only via recorded recovery; never reseal with new readings | E447 |
| M56-T16 | any | E242 duplicate or stale | Observation store | decision identity repeated or expected pointer revision differs | unchanged | Exact duplicate returns receipt; stale revision refuses pointer movement and retains history | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G56.1 | The request has the same program and revision, the same kind of check, and a deadline the running observation can meet | Request and the open observation's header | Not compatible: T01 opens a separate observation |
| G56.2 | Every declared reading has ended (Fresh, Stale or Unavailable with a cause) and every roster lane has a row | Attached readings; T2 observation contract | Do not seal; continue until the deadline, then T11 |
| G56.3 | The current pointer's evidence cut is not later than this observation's cut | Store, inside the publishing transaction | Do not move the pointer |
| G56.4 | Time remains within the command's ceiling (coordinator check 30 s including supervision and publication) | `RunContext` | Treat as passed |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Observation deadline (T3 8.1: coordinator check 30 s; fleet tick 45 s with a 5 s commit reserve; plan controller and flow check 30 s) | `RunContext` of the observation | E447 |

## Behavioral invariants

1. A sealed observation is never changed.
2. The current pointer never moves backwards in evidence time.
3. An observation writes observations only; it invokes no intervention and moves no case (T2 ObservationDoesNotMoveWork).
4. Every roster lane has exactly one row in a sealed observation.
5. An older result is valid for the caller that requested it even when a newer result owns the cache.

## Existing code

| Code | Disposition |
|---|---|
| `coordinator/store.rs` storage | Kept; verdict if-chain and reminder policy removed from it (they go to M08 and M14) |
| `coordinator/live.rs` collection | Changed: T2's bounded producer-fed observation over M50 |
| Fleet status, evidence and defect reporting (`evidence_complete`, audit 02 row 2) | Changed: fact-specific coverage instead of a report-wide flag |
| Cache and `cache status` | Kept (M51) |

## Checks

- Reachable: Open T01; Collecting T03; Sealed T05; Evaluated T07; Returned T08; Published T09; OlderThanCurrent T10; Failed T11.
- Every non-terminal state has an exit.
- T3 lists E056 to E059, E222 to E230, E240 to E242. Used: E056 to E059, E222 to E229 (T03, T04), E230 and E240 (T06), E242. E241 `journal.replay_completed` moves nothing here; drop it from this list.
- New: E446, E447.



## Authority dispositions

M08 owns verdicts; M56 only freezes, returns and publishes observations. Publication cannot mutate a sealed cut. A stale current-pointer read refuses pointer movement; durable history may still be written. If interrupted after sealing, recovery uses that immutable sealed observation and replays only publication, never recollection into the same identity.

## Input and output closure

Catalogue events named in rows: E056, E057, E058, E059, E222, E223, E229, E230, E240, E242, E446, E447. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| observation | String | 0..1 |  |
| program_revision | String | 0..1 |  |
| requesters | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| readings | JsonObject | 0..1 |  |
| verdict_reference | String | 0..1 |  |
| current_pointer_revision | Integer | 0..1 | min: 0 |
| publication_outcome | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M56_T01

Event: E056 `check.requested`. Actor: Coordinator, Stop hook or cadence. Guard: no compatible observation is Open or Collecting; exact evidence and authority are in Guards and Authority dispositions. Effects: Allocate observation ID; record requester, program revision, deadline. Emitted: none.

Pre: RevisionMatches

### M56_T02

Event: E056 from another caller. Actor: same. Guard: G56.1; exact evidence and authority are in Guards and Authority dispositions. Effects: The caller joins and will receive the same result (T08). Emitted: none.

Pre: RevisionMatches

### M56_T03

Event: E057 `check.observation_started`. Actor: Board collector. Guard: run budget granted; exact evidence and authority are in Guards and Authority dispositions. Effects: Start M50 readings under one `RunContext`. Emitted: E222 per reading.

Pre: RevisionMatches

### M56_T04

Event: E223 to E229 from its M50 readings. Actor: Source layer. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emitted: none.

Pre: RevisionMatches

### M56_T05

Event: E058 `check.observation_sealed`. Actor: Board collector. Guard: G56.2; exact evidence and authority are in Guards and Authority dispositions. Effects: Freeze the evidence cut; the record is immutable from here. Emitted: E058.

Pre: RevisionMatches

### M56_T06

Event: E240, E230 arriving after the cut time. Actor: Journal, cache. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Not included; they belong to the next observation. Emitted: none.

Pre: RevisionMatches

### M56_T07

Event: E059 `check.evaluated`. Actor: Board evaluator (M08). Guard: evaluated against the sealed cut only; exact evidence and authority are in Guards and Authority dispositions. Effects: Store verdict, reasons, actions, holds, lowest unfinished layer. Emitted: E059.

Pre: RevisionMatches

### M56_T08

Event: E446 `observation.returned`. Actor: Observation store. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Return the result to the requester and every joined caller. Emitted: E446.

Pre: RevisionMatches

### M56_T09

Event: E242 `observation.publication_decided`. Actor: Observation store. Guard: G56.3 (no observation with a later cut owns the current slot); exact evidence and authority are in Guards and Authority dispositions. Effects: One transaction: write the observation and move the "current" pointer. Emitted: E242 (published).

Pre: RevisionMatches

### M56_T10

Event: E242. Actor: Observation store. Guard: G56.3 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Write the observation as history; the current pointer does not move; the result stays valid for its requester. Emitted: E242 (older).

Pre: RevisionMatches

### M56_T11

Event: E447 `observation.failed`. Actor: Observation supervisor. Guard: G56.4 false (deadline, including supervision and publication reserve, passed); exact evidence and authority are in Guards and Authority dispositions. Effects: Reap collectors; record what was collected and the cause; no verdict. Emitted: E447.

Pre: RevisionMatches

### M56_T12

Event: E447. Actor: Observation store. Guard: store write failed; exact evidence and authority are in Guards and Authority dispositions. Effects: The caller has its result; nothing is published; the current pointer is untouched. Emitted: E447.

Pre: RevisionMatches

### M56_T13

Event: E056 naming the same observation ID. Actor: any. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: Return the stored record. Emitted: none.

Pre: RevisionMatches

### M56_T14

Event: requester process ended. Actor: Observation supervisor. Guard: no joined caller remains; exact evidence and authority are in Guards and Authority dispositions. Effects: as T11. Emitted: E447.

Pre: RevisionMatches

### M56_T15

Event: E447 interrupted. Actor: Observation supervisor. Guard: no return/publication receipt committed; exact evidence and authority are in Guards and Authority dispositions. Effects: Preserve sealed evidence as history; retry return/publication only via recorded recovery; never reseal with new readings. Emitted: E447.

Pre: RevisionMatches

### M56_T16

Event: E242 duplicate or stale. Actor: Observation store. Guard: decision identity repeated or expected pointer revision differs; exact evidence and authority are in Guards and Authority dispositions. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Open | Initial. Meaning and obligations defined by Transition decisions. |
| Collecting | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Sealed | Meaning and obligations defined by Transition decisions. |
| Evaluated | Meaning and obligations defined by Transition decisions. |
| Returned | Meaning and obligations defined by Transition decisions. |
| Published | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| OlderThanCurrent | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Open | Open | M56_T01 | RevisionMatches | |
| Open | Open | M56_T02 | RevisionMatches | |
| Collecting | Collecting | M56_T02 | RevisionMatches | |
| Open | Collecting | M56_T03 | RevisionMatches | |
| Collecting | Collecting | M56_T04 | RevisionMatches | |
| Collecting | Sealed | M56_T05 | RevisionMatches | |
| Collecting | Collecting | M56_T06 | RevisionMatches | |
| Sealed | Evaluated | M56_T07 | RevisionMatches | |
| Evaluated | Returned | M56_T08 | RevisionMatches | |
| Returned | Published | M56_T09 | RevisionMatches | |
| Returned | OlderThanCurrent | M56_T10 | RevisionMatches | |
| Open | Failed | M56_T11 | RevisionMatches | |
| Collecting | Failed | M56_T11 | RevisionMatches | |
| Sealed | Failed | M56_T11 | RevisionMatches | |
| Returned | Failed | M56_T12 | RevisionMatches | |
| Failed | Failed | M56_T13 | RevisionMatches | |
| Published | Published | M56_T13 | RevisionMatches | |
| OlderThanCurrent | OlderThanCurrent | M56_T13 | RevisionMatches | |
| Open | Failed | M56_T14 | RevisionMatches | |
| Collecting | Failed | M56_T14 | RevisionMatches | |
| Evaluated | Failed | M56_T15 | RevisionMatches | |
| Open | Open | M56_T16 | RevisionMatches | |
| Collecting | Collecting | M56_T16 | RevisionMatches | |
| Failed | Failed | M56_T16 | RevisionMatches | |
| Sealed | Sealed | M56_T16 | RevisionMatches | |
| Evaluated | Evaluated | M56_T16 | RevisionMatches | |
| Returned | Returned | M56_T16 | RevisionMatches | |
| Published | Published | M56_T16 | RevisionMatches | |
| OlderThanCurrent | OlderThanCurrent | M56_T16 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 16 decision rows, 8 states and 29 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
