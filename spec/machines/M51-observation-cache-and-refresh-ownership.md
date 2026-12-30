---
id: M51
title: "Observation cache and refresh ownership"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E440
    type: raises
  - target: ix://agent-ix/ix-board/E441
    type: raises
  - target: ix://agent-ix/ix-board/E227
    type: raises
  - target: ix://agent-ix/ix-board/E230
    type: raises
---
# M51. Observation cache and refresh ownership

New SPEC for SWM-1561. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board cache (`src/cache/`, SQLite `~/.cache/ix-board/linear.sqlite3`). **Subject:** one resource projection, keyed by source namespace, resource kind, resource ID and projection version. **Spec home:** `ix-board/spec/machines/observation-cache/`. **Initial:** Absent. **Terminal:** none for the resource. A refresh claim ends on publication, refusal, expiry or supersession.

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> RefreshClaimed: E440
    Fresh --> Expired: E002
    Fresh --> Dirty: E230
    Expired --> RefreshClaimed: E440
    Expired --> Dirty: E230
    Dirty --> Verifying: E006 or E008
    Dirty --> RefreshClaimed: E440 repair
    RefreshClaimed --> Refreshing: E224
    RefreshClaimed --> Absent: E441 no prior
    RefreshClaimed --> Expired: E441 prior kept
    RefreshClaimed --> Dirty: E230
    Refreshing --> Published: E226 same generation
    Refreshing --> Superseded: E226 generation moved
    Refreshing --> Unavailable: E228 no prior
    Refreshing --> Expired: E228 prior kept
    Verifying --> Published: E226
    Verifying --> Dirty: E228
    Published --> Fresh: E227
    Superseded --> Dirty: E441
    Unavailable --> RefreshClaimed: E440
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M51-T01 | Absent, Expired, Unavailable | E440 `cache.refresh_claimed` | Source layer for one run | G51.1 | RefreshClaimed | Insert `source_refresh_claims` row with owner, generation, expiry | E440 |
| M51-T02 | Absent, Expired, Unavailable | E440 attempted | Source layer | G51.1 false (another live claim) | unchanged | Caller waits, bounded; then re-reads the key (M50-T12) | none |
| M51-T03 | RefreshClaimed | E224 `source.fetch_started` | Claim owner | claim still owned and unexpired | Refreshing | Network read with no SQLite transaction open | none |
| M51-T04 | RefreshClaimed | E441 `cache.refresh_claim_ended` (released, held, deferred or expired before fetch) | Claim owner or claim clock | prior complete observation exists | Expired | Delete claim; prior observation stays | E441 |
| M51-T05 | RefreshClaimed | E441 | same | no prior observation | Absent | Delete claim | E441 |
| M51-T06 | Refreshing | E225 `source.page_received` | Provider adapter | independently keyed positive fact | Refreshing | Store that fact under its own key; enumeration stays incomplete | none |
| M51-T07 | Refreshing | E226 `source.validated` | Source validator | G51.3 and coverage Complete | Published | One transaction: write payload, provider revision, time, coverage; keep generation | none |
| M51-T08 | Refreshing | E226 | Source validator | G51.3 false | Superseded | Discard the result for the cache; the requesting run may still use it (M50-T30) | E441 (superseded) |
| M51-T09 | Refreshing | E226 | Source validator | coverage Partial | Expired or Absent (as T04, T05) | No publication of the projection | E441 |
| M51-T10 | Refreshing | E228 `source.failed` or E229 `source.deferred` | Source adapter | prior complete observation exists | Expired | Record failed refresh and cause; prior keeps its original timestamp | E441 |
| M51-T11 | Refreshing | E228 or E229 | Source adapter | no prior observation, or cache error | Unavailable | Record cause | E441 |
| M51-T12 | Refreshing, RefreshClaimed | E441 (claim expired; owner process gone) | Claim clock | claim expiry passed | Expired, Absent or Unavailable by prior | Another process may claim | E441 |
| M51-T13 | Published | E227 `source.published` | Cache | transaction committed | Fresh | Delete claim | E227 |
| M51-T14 | Fresh | E002 `evidence.expired` | Source clock | age exceeds the projection's freshness policy | Expired | none | E002 |
| M51-T15 | Fresh, Expired, RefreshClaimed, Refreshing, Unavailable | E230 `cache.invalidated` | Authorized mutation adapter, before a relevant mutation | G51.4 | Dirty | Generation becomes g+1 for this key and its derived facts only | E230 |
| M51-T16 | Dirty | E006 `effect.confirmed` or E008 `effect.uncertain` | Provider adapter | the mutation that dirtied the key has returned or its response was lost | Verifying | Start the bounded verification read (purpose Verification) | none |
| M51-T17 | Verifying | E226 | Source validator | read by immutable ID confirms the state; G51.3 | Published | Write verified generation | none |
| M51-T18 | Verifying | E228 or E229 | Source adapter | verification did not complete | Dirty | Record stays dirty; other keys stay usable | none |
| M51-T19 | Dirty | E440 (purpose Repair) | Source layer | G51.1; no mutation in flight for the key | RefreshClaimed | Bounded repair read | E440 |
| M51-T20 | Superseded | E441 | Cache | automatic, same step as T08 | Dirty | Delete claim | none |
| M51-T21 | any | E230 for a namespace, schema or credential change | Cache migration | none | Absent | Row unreadable under the new identity; never imported as fresh | E230 |
| M51-T22 | any | E227 or E226 repeated for an already published generation | Cache | duplicate | unchanged | none | none |

| M51-T23 | Verifying, RefreshClaimed, Refreshing | E228 interrupted | Claim owner recovery | current owner is proven gone or claim has expired | Dirty | Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh | E441 |
| M51-T24 | any | E227 stale claimant | Cache | claim generation, owner or revision differs | unchanged | Refuse publication; preserve current pointer and evidence | E441 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G51.1 | No unexpired claim exists for the key | `source_refresh_claims`, in one short SQLite transaction | Treat as claimed |
| G51.2 | A complete observation with a newer time than the caller's request exists | Cache row | Not present |
| G51.3 | The key's generation equals the generation read when the refresh began | Cache row, checked inside the publishing transaction | Do not publish |
| G51.4 | The invalidation names a specific entity (issue, PR, lane key); a table-wide or unpredicated invalidation is refused | Mutation adapter call | Refuse |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Freshness policy per projection (workspace 300 s, review whole-set cache retired, lead evidence 60 s, others as T1 3) | M51 | E002 |
| Refresh claim expiry | M51 | E441 |
| Bounded wait for another process's claim | M51 | E441 to the waiter |

## Behavioral invariants

1. A refresh that began at generation g publishes only at generation g.
2. A writer invalidates only the affected key and its derived facts. No statement deletes a whole table of observations.
3. A failed or uncertain write leaves its key Dirty until a bounded repair read settles it.
4. A crashed claim owner cannot block another process past the claim's expiry.
5. Negative observations are stored only with an exact scope and complete coverage, and are invalidated by a new relevant record or membership change.
6. The cache never stores credentials; cache identity includes endpoint, credential namespace, workspace identity and schema version.

## Existing code

| Code | Disposition |
|---|---|
| SQLite snapshot tables, migrations, workspace refresh lock | Kept |
| `workspace_review_records` whole-set review cache (#414) | Removed as the active read model; replaced by `review_comments`, `review_issue_state`, `review_pr_links` |
| `ControllerReviewCacheLock` (global lock across network I/O; `DELETE FROM workspace_review_records`) | Removed |
| `cache.rs` `RefreshOutcome`, `cache status` (audit 02 row 42) | Kept; outcomes become the rows above |
| `lead/evidence.rs`, `lead/reviews.rs` Relay-backed 60 s evidence | Changed: same generation rule; a transport failure is no longer returned as an absent value |
| `fleet/open_prs.rs` | Kept |

## Checks

- Reachable: Absent initial; RefreshClaimed T01; Refreshing T03; Published T07; Fresh T13; Expired T14; Dirty T15; Verifying T16; Superseded T08; Unavailable T11.
- Exits: every state has one; Published and Superseded leave in the same step that enters them.
- Events E223 to E230: E224 to E230 used. E223 `cache.lookup_completed` is this machine's output to M50 and moves nothing here.
- Not in T3's list for M51 and used: E002, E006, E008 (catalogue names M51 as an E002 consumer; E006 and E008 need M51 added), E440, E441.



## Authority dispositions

D086: protected mutation intent, execution, readback and success belong to M31. This cache only invalidates exact keys and accounts for observed generations. Claim expiry and wait bounds require a positive declared value no later than the run deadline; an absent bound forbids a refresh claim.

## Input and output closure

Catalogue events named in rows: E002, E006, E008, E224, E225, E226, E227, E228, E229, E230, E440, E441. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| cache_key | String | 0..1 |  |
| namespace | String | 0..1 |  |
| projection_version | String | 0..1 |  |
| generation | Integer | 0..1 | min: 0 |
| payload_reference | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| claim_owner | String | 0..1 |  |
| claim_expiry | Timestamp | 0..1 |  |
| mutation_in_flight | Boolean | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M51_T01

Event: E440 `cache.refresh_claimed`. Actor: Source layer for one run. Guard: G51.1; exact evidence and authority are in Guards and Authority dispositions. Effects: Insert `source_refresh_claims` row with owner, generation, expiry. Emitted: E440.

Pre: RevisionMatches

### M51_T02

Event: E440 attempted. Actor: Source layer. Guard: G51.1 false (another live claim); exact evidence and authority are in Guards and Authority dispositions. Effects: Caller waits, bounded; then re-reads the key (M50-T12). Emitted: none.

Pre: RevisionMatches

### M51_T03

Event: E224 `source.fetch_started`. Actor: Claim owner. Guard: claim still owned and unexpired; exact evidence and authority are in Guards and Authority dispositions. Effects: Network read with no SQLite transaction open. Emitted: none.

Pre: RevisionMatches

### M51_T04

Event: E441 `cache.refresh_claim_ended` (released, held, deferred or expired before fetch). Actor: Claim owner or claim clock. Guard: prior complete observation exists; exact evidence and authority are in Guards and Authority dispositions. Effects: Delete claim; prior observation stays. Emitted: E441.

Pre: RevisionMatches

### M51_T05

Event: E441. Actor: same. Guard: no prior observation; exact evidence and authority are in Guards and Authority dispositions. Effects: Delete claim. Emitted: E441.

Pre: RevisionMatches

### M51_T06

Event: E225 `source.page_received`. Actor: Provider adapter. Guard: independently keyed positive fact; exact evidence and authority are in Guards and Authority dispositions. Effects: Store that fact under its own key; enumeration stays incomplete. Emitted: none.

Pre: RevisionMatches

### M51_T07

Event: E226 `source.validated`. Actor: Source validator. Guard: G51.3 and coverage Complete; exact evidence and authority are in Guards and Authority dispositions. Effects: One transaction: write payload, provider revision, time, coverage; keep generation. Emitted: none.

Pre: RevisionMatches

### M51_T08

Event: E226. Actor: Source validator. Guard: G51.3 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Discard the result for the cache; the requesting run may still use it (M50-T30). Emitted: E441 (superseded).

Pre: RevisionMatches

### M51_T09

Event: E226. Actor: Source validator. Guard: coverage Partial; exact evidence and authority are in Guards and Authority dispositions. Effects: No publication of the projection. Emitted: E441.

Pre: RevisionMatches

### M51_T10

Event: E228 `source.failed` or E229 `source.deferred`. Actor: Source adapter. Guard: prior complete observation exists; exact evidence and authority are in Guards and Authority dispositions. Effects: Record failed refresh and cause; prior keeps its original timestamp. Emitted: E441.

Pre: RevisionMatches

### M51_T11

Event: E228 or E229. Actor: Source adapter. Guard: no prior observation, or cache error; exact evidence and authority are in Guards and Authority dispositions. Effects: Record cause. Emitted: E441.

Pre: RevisionMatches

### M51_T12

Event: E441 (claim expired; owner process gone). Actor: Claim clock. Guard: claim expiry passed; exact evidence and authority are in Guards and Authority dispositions. Effects: Another process may claim. Emitted: E441.

Pre: RevisionMatches

### M51_T13

Event: E227 `source.published`. Actor: Cache. Guard: transaction committed; exact evidence and authority are in Guards and Authority dispositions. Effects: Delete claim. Emitted: E227.

Pre: RevisionMatches

### M51_T14

Event: E002 `evidence.expired`. Actor: Source clock. Guard: age exceeds the projection's freshness policy; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E002.

Pre: RevisionMatches

### M51_T15

Event: E230 `cache.invalidated`. Actor: Authorized mutation adapter, before a relevant mutation. Guard: G51.4; exact evidence and authority are in Guards and Authority dispositions. Effects: Generation becomes g+1 for this key and its derived facts only. Emitted: E230.

Pre: RevisionMatches

### M51_T16

Event: E006 `effect.confirmed` or E008 `effect.uncertain`. Actor: Provider adapter. Guard: the mutation that dirtied the key has returned or its response was lost; exact evidence and authority are in Guards and Authority dispositions. Effects: Start the bounded verification read (purpose Verification). Emitted: none.

Pre: RevisionMatches

### M51_T17

Event: E226. Actor: Source validator. Guard: read by immutable ID confirms the state; G51.3; exact evidence and authority are in Guards and Authority dispositions. Effects: Write verified generation. Emitted: none.

Pre: RevisionMatches

### M51_T18

Event: E228 or E229. Actor: Source adapter. Guard: verification did not complete; exact evidence and authority are in Guards and Authority dispositions. Effects: Record stays dirty; other keys stay usable. Emitted: none.

Pre: RevisionMatches

### M51_T19

Event: E440 (purpose Repair). Actor: Source layer. Guard: G51.1; no mutation in flight for the key; exact evidence and authority are in Guards and Authority dispositions. Effects: Bounded repair read. Emitted: E440.

Pre: RevisionMatches

### M51_T20

Event: E441. Actor: Cache. Guard: automatic, same step as T08; exact evidence and authority are in Guards and Authority dispositions. Effects: Delete claim. Emitted: none.

Pre: RevisionMatches

### M51_T21

Event: E230 for a namespace, schema or credential change. Actor: Cache migration. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Row unreadable under the new identity; never imported as fresh. Emitted: E230.

Pre: RevisionMatches

### M51_T22

Event: E227 or E226 repeated for an already published generation. Actor: Cache. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M51_T23

Event: E228 interrupted. Actor: Claim owner recovery. Guard: current owner is proven gone or claim has expired; exact evidence and authority are in Guards and Authority dispositions. Effects: Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh. Emitted: E441.

Pre: RevisionMatches

### M51_T24

Event: E227 stale claimant. Actor: Cache. Guard: claim generation, owner or revision differs; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse publication; preserve current pointer and evidence. Emitted: E441.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Absent | Initial. Meaning and obligations defined by Transition decisions. |
| RefreshClaimed | Meaning and obligations defined by Transition decisions. |
| Fresh | Meaning and obligations defined by Transition decisions. |
| Expired | Meaning and obligations defined by Transition decisions. |
| Dirty | Meaning and obligations defined by Transition decisions. |
| Verifying | Meaning and obligations defined by Transition decisions. |
| Refreshing | Meaning and obligations defined by Transition decisions. |
| Published | Meaning and obligations defined by Transition decisions. |
| Superseded | Meaning and obligations defined by Transition decisions. |
| Unavailable | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Absent | RefreshClaimed | M51_T01 | RevisionMatches | |
| Expired | RefreshClaimed | M51_T01 | RevisionMatches | |
| Unavailable | RefreshClaimed | M51_T01 | RevisionMatches | |
| Absent | Absent | M51_T02 | RevisionMatches | |
| Expired | Expired | M51_T02 | RevisionMatches | |
| Unavailable | Unavailable | M51_T02 | RevisionMatches | |
| RefreshClaimed | Refreshing | M51_T03 | RevisionMatches | |
| RefreshClaimed | Expired | M51_T04 | RevisionMatches | |
| RefreshClaimed | Absent | M51_T05 | RevisionMatches | |
| Refreshing | Refreshing | M51_T06 | RevisionMatches | |
| Refreshing | Published | M51_T07 | RevisionMatches | |
| Refreshing | Superseded | M51_T08 | RevisionMatches | |
| Refreshing | Absent | M51_T09 | RevisionMatches | |
| Refreshing | Expired | M51_T09 | RevisionMatches | |
| Refreshing | Expired | M51_T10 | RevisionMatches | |
| Refreshing | Unavailable | M51_T11 | RevisionMatches | |
| RefreshClaimed | Absent | M51_T12 | RevisionMatches | |
| RefreshClaimed | Expired | M51_T12 | RevisionMatches | |
| RefreshClaimed | Unavailable | M51_T12 | RevisionMatches | |
| Refreshing | Absent | M51_T12 | RevisionMatches | |
| Refreshing | Expired | M51_T12 | RevisionMatches | |
| Refreshing | Unavailable | M51_T12 | RevisionMatches | |
| Published | Fresh | M51_T13 | RevisionMatches | |
| Fresh | Expired | M51_T14 | RevisionMatches | |
| RefreshClaimed | Dirty | M51_T15 | RevisionMatches | |
| Fresh | Dirty | M51_T15 | RevisionMatches | |
| Expired | Dirty | M51_T15 | RevisionMatches | |
| Refreshing | Dirty | M51_T15 | RevisionMatches | |
| Unavailable | Dirty | M51_T15 | RevisionMatches | |
| Dirty | Verifying | M51_T16 | RevisionMatches | |
| Verifying | Published | M51_T17 | RevisionMatches | |
| Verifying | Dirty | M51_T18 | RevisionMatches | |
| Dirty | RefreshClaimed | M51_T19 | RevisionMatches | |
| Superseded | Dirty | M51_T20 | RevisionMatches | |
| Absent | Absent | M51_T21 | RevisionMatches | |
| RefreshClaimed | Absent | M51_T21 | RevisionMatches | |
| Fresh | Absent | M51_T21 | RevisionMatches | |
| Expired | Absent | M51_T21 | RevisionMatches | |
| Dirty | Absent | M51_T21 | RevisionMatches | |
| Verifying | Absent | M51_T21 | RevisionMatches | |
| Refreshing | Absent | M51_T21 | RevisionMatches | |
| Published | Absent | M51_T21 | RevisionMatches | |
| Superseded | Absent | M51_T21 | RevisionMatches | |
| Unavailable | Absent | M51_T21 | RevisionMatches | |
| Absent | Absent | M51_T22 | RevisionMatches | |
| RefreshClaimed | RefreshClaimed | M51_T22 | RevisionMatches | |
| Fresh | Fresh | M51_T22 | RevisionMatches | |
| Expired | Expired | M51_T22 | RevisionMatches | |
| Dirty | Dirty | M51_T22 | RevisionMatches | |
| Verifying | Verifying | M51_T22 | RevisionMatches | |
| Refreshing | Refreshing | M51_T22 | RevisionMatches | |
| Published | Published | M51_T22 | RevisionMatches | |
| Superseded | Superseded | M51_T22 | RevisionMatches | |
| Unavailable | Unavailable | M51_T22 | RevisionMatches | |
| RefreshClaimed | Dirty | M51_T23 | RevisionMatches | |
| Verifying | Dirty | M51_T23 | RevisionMatches | |
| Refreshing | Dirty | M51_T23 | RevisionMatches | |
| Absent | Absent | M51_T24 | RevisionMatches | |
| RefreshClaimed | RefreshClaimed | M51_T24 | RevisionMatches | |
| Fresh | Fresh | M51_T24 | RevisionMatches | |
| Expired | Expired | M51_T24 | RevisionMatches | |
| Dirty | Dirty | M51_T24 | RevisionMatches | |
| Verifying | Verifying | M51_T24 | RevisionMatches | |
| Refreshing | Refreshing | M51_T24 | RevisionMatches | |
| Published | Published | M51_T24 | RevisionMatches | |
| Superseded | Superseded | M51_T24 | RevisionMatches | |
| Unavailable | Unavailable | M51_T24 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 24 decision rows, 10 states and 67 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
