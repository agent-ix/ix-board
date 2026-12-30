---
id: M54
title: "Incremental source cursor"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E229
    type: raises
  - target: ix://agent-ix/ix-board/E238
    type: raises
  - target: ix://agent-ix/ix-board/E237
    type: raises
  - target: ix://agent-ix/ix-board/E239
    type: raises
  - target: ix://agent-ix/ix-board/E443
    type: raises
  - target: ix://agent-ix/ix-board/E228
    type: raises
---
# M54. Incremental source cursor

New SPEC for SWM-1564. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board source layer. **Subject:** one source stream and canonical scope (for example GitHub changes of one repository, Linear structured review comments of one namespace, one Relay stream), row in `source_cursors`. **Spec home:** `ix-board/spec/machines/source-cursor/`. **Initial:** Uninitialized. **Terminal:** none; continuous.

```mermaid
stateDiagram-v2
    [*] --> Uninitialized
    Uninitialized --> Bootstrapping: E224
    Bootstrapping --> Bootstrapping: E225 more
    Bootstrapping --> Validating: E225 last
    Bootstrapping --> Partial: E229 or E228 gap
    Bootstrapping --> Interrupted: E228
    Committed --> Reading: E224
    Reading --> Reading: E225 more
    Reading --> Validating: E225 last
    Reading --> Partial: E229 or E228 gap
    Reading --> Interrupted: E228
    Partial --> Reading: E224 continuation
    Partial --> Bootstrapping: E224 continuation
    Validating --> Committed: E237
    Validating --> Repairing: E238
    Interrupted --> Reading: E224
    Interrupted --> Bootstrapping: E224
    Interrupted --> Repairing: E238
    Committed --> Repairing: E224 repair
    Repairing --> Committed: E239
    Repairing --> Partial: E229
    Repairing --> Invalidated: E443
    Committed --> Invalidated: E443
    Invalidated --> Bootstrapping: E224
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M54-T01 | Uninitialized, Invalidated | E224 `source.fetch_started` | Source adapter | budget for a bounded bootstrap page | Bootstrapping | Read the required population in bounded pages; store pending continuation | none |
| M54-T02 | Bootstrapping, Reading | E225 `source.page_received` | Provider adapter | continuation present, G54.1 | same state | Store rows keyed by stable source identity; store continuation apart from the watermark | none |
| M54-T03 | Bootstrapping, Reading | E225 | Provider adapter | no continuation | Validating | none | none |
| M54-T04 | Bootstrapping, Reading, Repairing | E229 `source.deferred` | Budget controller | page ceiling for this run reached | Partial | Keep continuation; watermark unchanged | E229 |
| M54-T05 | Bootstrapping, Reading | E228 `source.failed` (category `gap`: repeated or missing cursor, page bound) | Provider adapter | none | Partial | Drop the bad continuation; watermark unchanged | E238 |
| M54-T06 | Bootstrapping, Reading | E228 (transport, deadline, authentication) | Source adapter | none | Interrupted | Watermark unchanged; rows already stored stay (deduplicated by ID) | none |
| M54-T07 | Partial | E224 | Source adapter | continuation still valid | Bootstrapping if no watermark exists, else Reading | Resume from the continuation | none |
| M54-T08 | Partial, Interrupted | E224 | Source adapter | continuation absent or rejected by the provider | Bootstrapping if no watermark exists, else Reading | Restart from the last committed watermark minus overlap | none |
| M54-T09 | Validating | E237 `source.cursor_committed` | Ingestion controller | G54.2, G54.3 | Committed | One transaction: advance watermark to the completed observation's bound (not the command's finish time), record coverage | E237 |
| M54-T10 | Validating | E238 `source.gap_detected` | Ingestion controller | G54.2 false (ordering broken, overlap did not meet the previous interval, identity unstable) | Repairing | Watermark unchanged; name the missing interval | E238 |
| M54-T11 | Validating | E228 | Cache | transaction failed | Interrupted | Watermark unchanged | none |
| M54-T12 | Committed | E224 (purpose Observation) | Source adapter | a consumer needs coverage newer than the watermark | Reading | Read the update-ordered connection through the watermark with overlap (Linear delta overlap 60 s) | none |
| M54-T13 | Committed | E224 (purpose Repair) | Scheduled repair | a declared small repair batch is due | Repairing | Rotating revalidation in declared batches; never the full population in one run | none |
| M54-T14 | Interrupted | E238 | Ingestion controller | the interruption left an interval that the overlap cannot cover | Repairing | none | E238 |
| M54-T15 | Repairing | E225 then E239 `source.resumed` | Ingestion controller | repaired interval complete, G54.3 | Committed | Advance or confirm the watermark; record repaired coverage | E239 |
| M54-T16 | Repairing | E228 | Source adapter | none | Repairing | Keep the gap open; next repair batch retries | none |
| M54-T17 | Committed, Repairing, Partial, Interrupted | E443 `source.cursor_invalidated` | Cache migration or ingestion controller | namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed | Invalidated | Discard watermark and continuation; rows stay as dated history, not as current coverage | E443 |
| M54-T18 | any | E225 carrying rows already stored | Provider adapter | duplicate by stable ID | unchanged | Deduplicate; no second downstream event | none |
| M54-T19 | Committed | E237 repeated | Ingestion controller | same watermark | unchanged | none | none |

| M54-T20 | Validating | E238 unknown provider semantics | Ingestion controller | G54.3 unknown or false | Repairing | Retain previous watermark; open named coverage gap | E238 |
| M54-T21 | Bootstrapping, Reading, Repairing | E228 cancelled | Source adapter | run cancellation or interruption | Interrupted | Keep committed watermark and independently stored positive rows; discard unverified continuation | E228 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G54.1 | Remaining page permits and time in the run | `RunBudget` | Stop (T04) |
| G54.2 | Pages are consistently ordered, the overlap reaches the previous committed interval, and source identities are stable | Page contents and the stored cursor | Gap (T10) |
| G54.3 | The committed interval is completely covered, including closed, merged, edited and deleted records where the provider reports them | Validator; provider contract tests | Do not advance |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Overlap window per stream | M54 | none; it is a parameter of the read |
| Repair rotation schedule | M57 cadence | E244, which leads to T13 |
| Clock-skew allowance | M54 | none; widens the overlap |

## Behavioral invariants

1. A failed page leaves the successful watermark unchanged.
2. The watermark advances from a completed observation only.
3. Continuation is stored separately from the watermark.
4. Resume never duplicates a downstream event.
5. Where the provider cannot report edits, deletions or records that stop matching a filter, authoritative absence is never concluded from the cursor; a fresh targeted read is required (T1 6.3).
6. Bootstrap and repair advance through a persistent, bounded, fair continuation; the same evidence is not deferred forever.

## Existing code

| Code | Disposition |
|---|---|
| `linear.rs::fetch_workspace_delta` (60 s overlap) | Kept |
| `factory/ingest/repo.rs` ingest cursor; `fleet/github/changes.rs` open and recent merged connections | Changed: one persisted change index per repository |
| `fleet/github/changes.rs::pushes` (one conditional GET per PR head branch per run) | Changed: refreshed only when head or branch changes or a rule requires it |
| Ledger cursors and coverage markers in `fleet/live.rs`, `fleet/tick/pr.rs` | Kept; gaps isolated per stream |
| `team_metrics/history.rs`, `halt/wait_journal.rs` stream pages | Kept |

## Checks

- Reachable: Uninitialized initial; Bootstrapping T01; Validating T03; Committed T09; Reading T12; Partial T04; Interrupted T06; Repairing T10; Invalidated T17.
- Every state has an exit.
- T3 lists E224 to E230, E237 to E239. Used: E224, E225, E228, E229, E237, E238, E239. Not used: E226, E227 (the cursor's own validation ends in E237 or E238), E230 (replaced here by E443, because E230 is issued by a mutation adapter for one entity).
- New: E443.



## Authority dispositions

D084 requires provider contract evidence for edits, deletes and filter exit. Until qualified, G54.3 blocks authoritative absence and interval completion that depends on those semantics. Independently observed positive records remain usable; a fresh immutable-ID read can establish the particular missing fact. The 60 s Linear delta overlap is sourced; other overlap/skew values must be declared by the adapter and never guessed.

## Input and output closure

Catalogue events named in rows: E224, E225, E228, E229, E237, E238, E239, E443. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| source_stream | String | 0..1 |  |
| canonical_scope | String | 0..1 |  |
| committed_watermark | String | 0..1 |  |
| pending_continuation | String | 0..1 |  |
| provider_semantic_qualification | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| gap_interval | JsonObject | 0..1 |  |
| overlap_seconds | Integer | 0..1 | min: 0 |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M54_T01

Event: E224 `source.fetch_started`. Actor: Source adapter. Guard: budget for a bounded bootstrap page; exact evidence and authority are in Guards and Authority dispositions. Effects: Read the required population in bounded pages; store pending continuation. Emitted: none.

Pre: RevisionMatches

### M54_T02

Event: E225 `source.page_received`. Actor: Provider adapter. Guard: continuation present, G54.1; exact evidence and authority are in Guards and Authority dispositions. Effects: Store rows keyed by stable source identity; store continuation apart from the watermark. Emitted: none.

Pre: RevisionMatches

### M54_T03

Event: E225. Actor: Provider adapter. Guard: no continuation; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M54_T04

Event: E229 `source.deferred`. Actor: Budget controller. Guard: page ceiling for this run reached; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep continuation; watermark unchanged. Emitted: E229.

Pre: RevisionMatches

### M54_T05

Event: E228 `source.failed` (category `gap`: repeated or missing cursor, page bound). Actor: Provider adapter. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Drop the bad continuation; watermark unchanged. Emitted: E238.

Pre: RevisionMatches

### M54_T06

Event: E228 (transport, deadline, authentication). Actor: Source adapter. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Watermark unchanged; rows already stored stay (deduplicated by ID). Emitted: none.

Pre: RevisionMatches

### M54_T07

Event: E224. Actor: Source adapter. Guard: continuation still valid; exact evidence and authority are in Guards and Authority dispositions. Effects: Resume from the continuation. Emitted: none.

Pre: RevisionMatches

### M54_T08

Event: E224. Actor: Source adapter. Guard: continuation absent or rejected by the provider; exact evidence and authority are in Guards and Authority dispositions. Effects: Restart from the last committed watermark minus overlap. Emitted: none.

Pre: RevisionMatches

### M54_T09

Event: E237 `source.cursor_committed`. Actor: Ingestion controller. Guard: G54.2, G54.3; exact evidence and authority are in Guards and Authority dispositions. Effects: One transaction: advance watermark to the completed observation's bound (not the command's finish time), record coverage. Emitted: E237.

Pre: RevisionMatches

### M54_T10

Event: E238 `source.gap_detected`. Actor: Ingestion controller. Guard: G54.2 false (ordering broken, overlap did not meet the previous interval, identity unstable); exact evidence and authority are in Guards and Authority dispositions. Effects: Watermark unchanged; name the missing interval. Emitted: E238.

Pre: RevisionMatches

### M54_T11

Event: E228. Actor: Cache. Guard: transaction failed; exact evidence and authority are in Guards and Authority dispositions. Effects: Watermark unchanged. Emitted: none.

Pre: RevisionMatches

### M54_T12

Event: E224 (purpose Observation). Actor: Source adapter. Guard: a consumer needs coverage newer than the watermark; exact evidence and authority are in Guards and Authority dispositions. Effects: Read the update-ordered connection through the watermark with overlap (Linear delta overlap 60 s). Emitted: none.

Pre: RevisionMatches

### M54_T13

Event: E224 (purpose Repair). Actor: Scheduled repair. Guard: a declared small repair batch is due; exact evidence and authority are in Guards and Authority dispositions. Effects: Rotating revalidation in declared batches; never the full population in one run. Emitted: none.

Pre: RevisionMatches

### M54_T14

Event: E238. Actor: Ingestion controller. Guard: the interruption left an interval that the overlap cannot cover; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E238.

Pre: RevisionMatches

### M54_T15

Event: E225 then E239 `source.resumed`. Actor: Ingestion controller. Guard: repaired interval complete, G54.3; exact evidence and authority are in Guards and Authority dispositions. Effects: Advance or confirm the watermark; record repaired coverage. Emitted: E239.

Pre: RevisionMatches

### M54_T16

Event: E228. Actor: Source adapter. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep the gap open; next repair batch retries. Emitted: none.

Pre: RevisionMatches

### M54_T17

Event: E443 `source.cursor_invalidated`. Actor: Cache migration or ingestion controller. Guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed; exact evidence and authority are in Guards and Authority dispositions. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emitted: E443.

Pre: RevisionMatches

### M54_T18

Event: E225 carrying rows already stored. Actor: Provider adapter. Guard: duplicate by stable ID; exact evidence and authority are in Guards and Authority dispositions. Effects: Deduplicate; no second downstream event. Emitted: none.

Pre: RevisionMatches

### M54_T19

Event: E237 repeated. Actor: Ingestion controller. Guard: same watermark; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M54_T20

Event: E238 unknown provider semantics. Actor: Ingestion controller. Guard: G54.3 unknown or false; exact evidence and authority are in Guards and Authority dispositions. Effects: Retain previous watermark; open named coverage gap. Emitted: E238.

Pre: RevisionMatches

### M54_T21

Event: E228 cancelled. Actor: Source adapter. Guard: run cancellation or interruption; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep committed watermark and independently stored positive rows; discard unverified continuation. Emitted: E228.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Uninitialized | Initial. Meaning and obligations defined by Transition decisions. |
| Bootstrapping | Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Partial | Meaning and obligations defined by Transition decisions. |
| Interrupted | Meaning and obligations defined by Transition decisions. |
| Committed | Meaning and obligations defined by Transition decisions. |
| Reading | Meaning and obligations defined by Transition decisions. |
| Repairing | Meaning and obligations defined by Transition decisions. |
| Invalidated | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Uninitialized | Bootstrapping | M54_T01 | RevisionMatches | |
| Invalidated | Bootstrapping | M54_T01 | RevisionMatches | |
| Bootstrapping | Bootstrapping | M54_T02 | RevisionMatches | |
| Reading | Reading | M54_T02 | RevisionMatches | |
| Bootstrapping | Validating | M54_T03 | RevisionMatches | |
| Reading | Validating | M54_T03 | RevisionMatches | |
| Bootstrapping | Partial | M54_T04 | RevisionMatches | |
| Reading | Partial | M54_T04 | RevisionMatches | |
| Repairing | Partial | M54_T04 | RevisionMatches | |
| Bootstrapping | Partial | M54_T05 | RevisionMatches | |
| Reading | Partial | M54_T05 | RevisionMatches | |
| Bootstrapping | Interrupted | M54_T06 | RevisionMatches | |
| Reading | Interrupted | M54_T06 | RevisionMatches | |
| Partial | Bootstrapping | M54_T07 | RevisionMatches | |
| Partial | Reading | M54_T07 | RevisionMatches | |
| Partial | Bootstrapping | M54_T08 | RevisionMatches | |
| Partial | Reading | M54_T08 | RevisionMatches | |
| Interrupted | Bootstrapping | M54_T08 | RevisionMatches | |
| Interrupted | Reading | M54_T08 | RevisionMatches | |
| Validating | Committed | M54_T09 | RevisionMatches | |
| Validating | Repairing | M54_T10 | RevisionMatches | |
| Validating | Interrupted | M54_T11 | RevisionMatches | |
| Committed | Reading | M54_T12 | RevisionMatches | |
| Committed | Repairing | M54_T13 | RevisionMatches | |
| Interrupted | Repairing | M54_T14 | RevisionMatches | |
| Repairing | Committed | M54_T15 | RevisionMatches | |
| Repairing | Repairing | M54_T16 | RevisionMatches | |
| Partial | Invalidated | M54_T17 | RevisionMatches | |
| Interrupted | Invalidated | M54_T17 | RevisionMatches | |
| Committed | Invalidated | M54_T17 | RevisionMatches | |
| Repairing | Invalidated | M54_T17 | RevisionMatches | |
| Uninitialized | Uninitialized | M54_T18 | RevisionMatches | |
| Bootstrapping | Bootstrapping | M54_T18 | RevisionMatches | |
| Validating | Validating | M54_T18 | RevisionMatches | |
| Partial | Partial | M54_T18 | RevisionMatches | |
| Interrupted | Interrupted | M54_T18 | RevisionMatches | |
| Committed | Committed | M54_T18 | RevisionMatches | |
| Reading | Reading | M54_T18 | RevisionMatches | |
| Repairing | Repairing | M54_T18 | RevisionMatches | |
| Invalidated | Invalidated | M54_T18 | RevisionMatches | |
| Committed | Committed | M54_T19 | RevisionMatches | |
| Validating | Repairing | M54_T20 | RevisionMatches | |
| Bootstrapping | Interrupted | M54_T21 | RevisionMatches | |
| Reading | Interrupted | M54_T21 | RevisionMatches | |
| Repairing | Interrupted | M54_T21 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 21 decision rows, 9 states and 45 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
