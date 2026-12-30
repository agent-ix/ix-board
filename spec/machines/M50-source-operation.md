---
id: M50
title: "Source operation"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E228
    type: raises
  - target: ix://agent-ix/ix-board/E229
    type: raises
  - target: ix://agent-ix/ix-board/E440
    type: raises
  - target: ix://agent-ix/ix-board/E224
    type: raises
  - target: ix://agent-ix/ix-board/E442
    type: raises
  - target: ix://agent-ix/ix-board/E235
    type: raises
  - target: ix://agent-ix/ix-board/E227
    type: raises
  - target: ix://agent-ix/ix-board/E441
    type: raises
---
# M50. Source operation

New SPEC for SWM-1560. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board source layer (`src/source/`). **Subject:** one external reading, identified by source run ID plus operation sequence. **Spec home:** `ix-board/spec/machines/source-operation/`. **Initial:** Requested. **Terminal:** FreshHit, Fresh, Held, Deferred, TimedOut, Failed, Incomplete.

A terminal state other than FreshHit or Fresh returns `Reading::Stale` when a complete earlier observation exists and the consumer's requirement permits it (T1 4.4), otherwise `Reading::Unavailable`. The returned value does not change the terminal state.

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> CacheLookup: E222
    Requested --> Deferred: E229
    CacheLookup --> FreshHit: E223 fresh
    CacheLookup --> Miss: E223 absent
    CacheLookup --> Expired: E223 expired
    CacheLookup --> Invalidated: E223 dirty or invalid
    CacheLookup --> Failed: E228
    Miss --> Admission
    Expired --> Admission
    Invalidated --> Admission
    Admission --> Admitted: E232
    Admission --> Held: E233
    Admission --> Deferred: E229
    Admitted --> Fetching: E224
    Admitted --> TimedOut: E228 deadline
    Fetching --> Fetching: E225 more pages
    Fetching --> Validating: E225 last page
    Fetching --> TimedOut: E228 deadline
    Fetching --> Failed: E228
    Fetching --> Incomplete: E228 gap
    Fetching --> Deferred: E229
    Validating --> Publishing: E226 complete
    Validating --> Incomplete: E226 partial
    Validating --> Failed: E228
    Publishing --> Fresh: E227
    Publishing --> Failed: E228
    FreshHit --> [*]
    Fresh --> [*]
    Held --> [*]
    Deferred --> [*]
    TimedOut --> [*]
    Failed --> [*]
    Incomplete --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M50-T01 | (none) | E222 `source.requested` | Board command | G50.1, G50.2 | Requested | Create `source_attempts` row | none |
| M50-T02 | (none) | E222 | Board command | G50.1 false (operation not in the command contract) | Failed | Record refusal; no dispatch | E228 (category `undeclared`) |
| M50-T03 | Requested | E222 accepted | Source layer | G50.3 | CacheLookup | Read cache key, no network | none |
| M50-T04 | Requested | E229 `source.deferred` | Budget controller | G50.3 false (run deadline passed or command ceiling already spent) | Deferred | Record unfinished work for continuation | E229 |
| M50-T05 | CacheLookup | E223 `cache.lookup_completed` | Cache (M51) | G50.4 | FreshHit | Return `Fresh`; charge no request | none |
| M50-T06 | CacheLookup | E223 | Cache | entry absent | Miss | none | none |
| M50-T07 | CacheLookup | E223 | Cache | entry present, G50.4 false by age or by requirement | Expired | Keep the old observation as the stale candidate | none |
| M50-T08 | CacheLookup | E223 | Cache | entry Dirty, wrong namespace, future timestamp or invalid generation | Invalidated | Old observation is not a stale candidate when it is invalid; a Dirty one may be shown only under `DisplayWithin` | none |
| M50-T09 | CacheLookup | E228 `source.failed` | Cache | cache unreadable | Failed | Return `Unavailable(Failed)` | E228 |
| M50-T10 | Miss, Expired, Invalidated | (internal, same step) | Source layer | G50.5 (policy allows a live read; a cache-only caller does not) | Admission | Ask M51 for the refresh claim, then M53 for a reservation | E440 through M51 |
| M50-T11 | Miss, Expired, Invalidated | E229 | Source layer | G50.5 false (cache-only policy, for example the controller's workspace read) | Deferred | Name the missing fact and the next eligible refresh | E229 |
| M50-T12 | Admission | E223 (second lookup) | Cache | another process published while this one waited for the claim (G51.2) and G50.4 | FreshHit | Release wait; no request | none |
| M50-T13 | Admission | E232 `quota.reserved` | Quota gate (M53) | G50.6 | Admitted | Hold reservation | none |
| M50-T14 | Admission | E233 `quota.held` | Quota gate | hold reason from M52 | Held | Return `Held` with retry time | none |
| M50-T15 | Admission | E229 | Budget controller | command ceiling for this source exhausted, or minimum cost exceeds remaining allowance | Deferred | Persist continuation or dirty work list | E229 |
| M50-T16 | Admission | E441 `cache.refresh_claim_ended` (wait bound reached) | Cache | claim not obtained within its bounded wait | Deferred | none | E229 |
| M50-T17 | Admitted | E224 `source.fetch_started` | Source adapter | G50.3 | Fetching | Dispatch exactly one request per reservation | E224 |
| M50-T18 | Admitted | E228 (category `deadline`) | Source adapter | G50.3 false before dispatch | TimedOut | Release reservation unspent (M53 Expired) | E228, E442 |
| M50-T19 | Fetching | E225 `source.page_received` | Provider adapter | continuation present, G50.7 | Fetching | New reservation per further page through M53; independently keyed positive facts may be stored (T1 4.4) | none |
| M50-T20 | Fetching | E225 | Provider adapter | no continuation | Validating | none | none |
| M50-T21 | Fetching | E228 (category `deadline`) | Source adapter | request or aggregate deadline expired | TimedOut | Cancel and reap the request; M53 settles it Uncertain | E228 |
| M50-T22 | Fetching | E228 (category `gap`) | Provider adapter | missing cursor, repeated cursor, page bound reached or missing alias | Incomplete | Never replace a complete cached snapshot | E228 |
| M50-T23 | Fetching | E228 (authentication, permission, transport, decode) | Provider adapter | none | Failed | none | E228 |
| M50-T24 | Fetching | E229 | Budget controller | G50.7 false (no budget for the next page) | Deferred | Store continuation separately from the last successful watermark | E229 |
| M50-T25 | Fetching | E235 `quota.backoff_started` | Provider adapter | provider rate limit on this request | Held | M52 enters ServerBackoff | E235 |
| M50-T26 | Validating | E226 `source.validated` | Source validator | coverage Complete | Publishing | none | none |
| M50-T27 | Validating | E226 | Source validator | coverage Partial | Incomplete | Per-entity results returned as a `Batch` with gaps named | E228 (category `gap`) |
| M50-T28 | Validating | E228 | Source validator | payload malformed | Failed | none | E228 |
| M50-T29 | Publishing | E227 `source.published` | Cache (M51) | G51.3 (generation unchanged) | Fresh | Return `Fresh` | E227 |
| M50-T30 | Publishing | E227 refused | Cache | G51.3 false (a writer advanced the generation) | Fresh for this caller only | The value is returned to this caller with its own timestamp; it does not own the cache key | E441 (superseded) |
| M50-T31 | Publishing | E228 | Cache | store write failed | Failed | Value is not returned as Fresh | E228 |
| M50-T32 | any non-terminal | E228 (category `cancelled`) | Board command | the run ended or was interrupted | Failed | Reap subprocess; settle or mark Uncertain in M53; release claim | E228 |
| M50-T33 | any terminal | E222 with the same run and sequence | Board command | duplicate | unchanged | Return the recorded result; no second dispatch | none |

| M50-T34 | Validating, Publishing | E228 recovery | Observation supervisor | interrupted run; no terminal result committed | Failed | Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery | E228 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G50.1 | The operation is declared in the run's command contract (T1 7.1) | Command contract registry, Board source layer | Refuse (T02) |
| G50.2 | Caller class is derived from parsed command and scheduling context, not from a label | `RunContext`, Board | Treat as background |
| G50.3 | The run's absolute deadline has not passed | Monotonic clock in `RunContext` | Treat as passed |
| G50.4 | Cached observation satisfies the declared requirement: `FreshComplete`, `FreshPositive` or `DisplayWithin(d)` (T1 5) | Cache row: time, coverage, generation; M51 | Treat as not satisfied |
| G50.5 | The caller's read policy allows a live refresh | Command contract | Cache-only |
| G50.6 | Reservation granted for every applicable quota dimension | M53 | Not granted |
| G50.7 | Remaining request permits and time cover the next page | `RunBudget` | Not covered |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Run deadline (one per command; T3 8.1 ceilings) | `RunContext` | E228 category `deadline` |
| Per-request timeout, shortened by the run deadline | Source adapter | E228 category `deadline` |
| Refresh-claim wait | M51 | E441 |

## Behavioral invariants

1. One reservation, one dispatch. Retries, 304 answers, authentication probes and child-process requests each need their own reservation.
2. A missing reading invalidates only the conclusions that depend on it.
3. An incomplete scan never replaces a complete cached snapshot.
4. A successful empty result is `Fresh` with complete coverage; it is distinct from a lookup that did not finish.
5. A deadline is never restarted per repository, page or retry.
6. No read continues after its command has returned.

## Existing code

| Code | Disposition |
|---|---|
| `linear.rs::request_within`, `GraphQl::call`, `BoundedLinear`, `ReadService` | Kept as the Linear transport behind `LinearSource` |
| `fleet/github.rs`, `fleet/github/changes.rs`, raw `gh --paginate` data calls | GitHub client kept as the single implementation; `gh` data subprocesses removed |
| `reconcile.rs` repository-wide branch listing | Removed (T1 6.4) |
| `fleet/live.rs::PromHttp`, `PrometheusSeries::host_series` | Changed: per-series results instead of `?` across a host |
| `program_store.rs`, `fleet/lane_scope.rs`, direct Redis reads | Kept behind `RelaySource`; batch reads decode each entry independently |
| `linear.rs::auth_status` raw `.send()` | Removed as a bypass; becomes a counted operation |
| `read_bound.rs` | Kept; supplies the deadline machinery |
| `request_runs` (audit 02 row 48, no requirement) | Becomes the `source_runs` and `source_attempts` contract |

The audit lists no implemented transitions for this part; it found criteria only.

## Checks

- Reachable: Requested T01; CacheLookup T03; FreshHit T05; Miss T06; Expired T07; Invalidated T08; Admission T10; Admitted T13; Fetching T17; Validating T20; Publishing T26; Fresh T29; Held T14; Deferred T04; TimedOut T18; Failed T09; Incomplete T22.
- Every non-terminal state has an exit, and T32 gives each one a cancellation exit.
- Events E222 to E230: E222 to E229 used. E230 `cache.invalidated` is consumed by M51; M50 sees its result through E223 (T08).
- Events used that T3 does not list for M50: E232, E235 (see register changes).



## Authority dispositions

D079–D081 decoding is defined in M55; M50 transports bytes and cannot derive authority from a successful read. An undeclared command operation is refused at G50.1. The sourced operation registry is [EVIDENCE-OPERATIONS](../contracts/EVIDENCE-OPERATIONS.md).

## Input and output closure

Catalogue events named in rows: E222, E223, E224, E225, E226, E227, E228, E229, E232, E233, E235, E440, E441, E442. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| source_run | String | 0..1 |  |
| operation_sequence | Integer | 0..1 | min: 0 |
| command_contract_revision | String | 0..1 |  |
| caller_class | String | 0..1 |  |
| absolute_deadline | Timestamp | 0..1 |  |
| remaining_source_permits | Integer | 0..1 | min: 0 |
| requirement | String | 0..1 |  |
| cache_key | String | 0..1 |  |
| reservation | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M50_T01

Event: E222 `source.requested`. Actor: Board command. Guard: G50.1, G50.2; exact evidence and authority are in Guards and Authority dispositions. Effects: Create `source_attempts` row. Emitted: none.

Pre: RevisionMatches

### M50_T02

Event: E222. Actor: Board command. Guard: G50.1 false (operation not in the command contract); exact evidence and authority are in Guards and Authority dispositions. Effects: Record refusal; no dispatch. Emitted: E228 (category `undeclared`).

Pre: RevisionMatches

### M50_T03

Event: E222 accepted. Actor: Source layer. Guard: G50.3; exact evidence and authority are in Guards and Authority dispositions. Effects: Read cache key, no network. Emitted: none.

Pre: RevisionMatches

### M50_T04

Event: E229 `source.deferred`. Actor: Budget controller. Guard: G50.3 false (run deadline passed or command ceiling already spent); exact evidence and authority are in Guards and Authority dispositions. Effects: Record unfinished work for continuation. Emitted: E229.

Pre: RevisionMatches

### M50_T05

Event: E223 `cache.lookup_completed`. Actor: Cache (M51). Guard: G50.4; exact evidence and authority are in Guards and Authority dispositions. Effects: Return `Fresh`; charge no request. Emitted: none.

Pre: RevisionMatches

### M50_T06

Event: E223. Actor: Cache. Guard: entry absent; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M50_T07

Event: E223. Actor: Cache. Guard: entry present, G50.4 false by age or by requirement; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep the old observation as the stale candidate. Emitted: none.

Pre: RevisionMatches

### M50_T08

Event: E223. Actor: Cache. Guard: entry Dirty, wrong namespace, future timestamp or invalid generation; exact evidence and authority are in Guards and Authority dispositions. Effects: Old observation is not a stale candidate when it is invalid; a Dirty one may be shown only under `DisplayWithin`. Emitted: none.

Pre: RevisionMatches

### M50_T09

Event: E228 `source.failed`. Actor: Cache. Guard: cache unreadable; exact evidence and authority are in Guards and Authority dispositions. Effects: Return `Unavailable(Failed)`. Emitted: E228.

Pre: RevisionMatches

### M50_T10

Event: (internal, same step). Actor: Source layer. Guard: G50.5 (policy allows a live read; a cache-only caller does not); exact evidence and authority are in Guards and Authority dispositions. Effects: Ask M51 for the refresh claim, then M53 for a reservation. Emitted: E440 through M51.

Pre: RevisionMatches

### M50_T11

Event: E229. Actor: Source layer. Guard: G50.5 false (cache-only policy, for example the controller's workspace read); exact evidence and authority are in Guards and Authority dispositions. Effects: Name the missing fact and the next eligible refresh. Emitted: E229.

Pre: RevisionMatches

### M50_T12

Event: E223 (second lookup). Actor: Cache. Guard: another process published while this one waited for the claim (G51.2) and G50.4; exact evidence and authority are in Guards and Authority dispositions. Effects: Release wait; no request. Emitted: none.

Pre: RevisionMatches

### M50_T13

Event: E232 `quota.reserved`. Actor: Quota gate (M53). Guard: G50.6; exact evidence and authority are in Guards and Authority dispositions. Effects: Hold reservation. Emitted: none.

Pre: RevisionMatches

### M50_T14

Event: E233 `quota.held`. Actor: Quota gate. Guard: hold reason from M52; exact evidence and authority are in Guards and Authority dispositions. Effects: Return `Held` with retry time. Emitted: none.

Pre: RevisionMatches

### M50_T15

Event: E229. Actor: Budget controller. Guard: command ceiling for this source exhausted, or minimum cost exceeds remaining allowance; exact evidence and authority are in Guards and Authority dispositions. Effects: Persist continuation or dirty work list. Emitted: E229.

Pre: RevisionMatches

### M50_T16

Event: E441 `cache.refresh_claim_ended` (wait bound reached). Actor: Cache. Guard: claim not obtained within its bounded wait; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E229.

Pre: RevisionMatches

### M50_T17

Event: E224 `source.fetch_started`. Actor: Source adapter. Guard: G50.3; exact evidence and authority are in Guards and Authority dispositions. Effects: Dispatch exactly one request per reservation. Emitted: E224.

Pre: RevisionMatches

### M50_T18

Event: E228 (category `deadline`). Actor: Source adapter. Guard: G50.3 false before dispatch; exact evidence and authority are in Guards and Authority dispositions. Effects: Release reservation unspent (M53 Expired). Emitted: E228, E442.

Pre: RevisionMatches

### M50_T19

Event: E225 `source.page_received`. Actor: Provider adapter. Guard: continuation present, G50.7; exact evidence and authority are in Guards and Authority dispositions. Effects: New reservation per further page through M53; independently keyed positive facts may be stored (T1 4.4). Emitted: none.

Pre: RevisionMatches

### M50_T20

Event: E225. Actor: Provider adapter. Guard: no continuation; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M50_T21

Event: E228 (category `deadline`). Actor: Source adapter. Guard: request or aggregate deadline expired; exact evidence and authority are in Guards and Authority dispositions. Effects: Cancel and reap the request; M53 settles it Uncertain. Emitted: E228.

Pre: RevisionMatches

### M50_T22

Event: E228 (category `gap`). Actor: Provider adapter. Guard: missing cursor, repeated cursor, page bound reached or missing alias; exact evidence and authority are in Guards and Authority dispositions. Effects: Never replace a complete cached snapshot. Emitted: E228.

Pre: RevisionMatches

### M50_T23

Event: E228 (authentication, permission, transport, decode). Actor: Provider adapter. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E228.

Pre: RevisionMatches

### M50_T24

Event: E229. Actor: Budget controller. Guard: G50.7 false (no budget for the next page); exact evidence and authority are in Guards and Authority dispositions. Effects: Store continuation separately from the last successful watermark. Emitted: E229.

Pre: RevisionMatches

### M50_T25

Event: E235 `quota.backoff_started`. Actor: Provider adapter. Guard: provider rate limit on this request; exact evidence and authority are in Guards and Authority dispositions. Effects: M52 enters ServerBackoff. Emitted: E235.

Pre: RevisionMatches

### M50_T26

Event: E226 `source.validated`. Actor: Source validator. Guard: coverage Complete; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M50_T27

Event: E226. Actor: Source validator. Guard: coverage Partial; exact evidence and authority are in Guards and Authority dispositions. Effects: Per-entity results returned as a `Batch` with gaps named. Emitted: E228 (category `gap`).

Pre: RevisionMatches

### M50_T28

Event: E228. Actor: Source validator. Guard: payload malformed; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E228.

Pre: RevisionMatches

### M50_T29

Event: E227 `source.published`. Actor: Cache (M51). Guard: G51.3 (generation unchanged); exact evidence and authority are in Guards and Authority dispositions. Effects: Return `Fresh`. Emitted: E227.

Pre: RevisionMatches

### M50_T30

Event: E227 refused. Actor: Cache. Guard: G51.3 false (a writer advanced the generation); exact evidence and authority are in Guards and Authority dispositions. Effects: The value is returned to this caller with its own timestamp; it does not own the cache key. Emitted: E441 (superseded).

Pre: RevisionMatches

### M50_T31

Event: E228. Actor: Cache. Guard: store write failed; exact evidence and authority are in Guards and Authority dispositions. Effects: Value is not returned as Fresh. Emitted: E228.

Pre: RevisionMatches

### M50_T32

Event: E228 (category `cancelled`). Actor: Board command. Guard: the run ended or was interrupted; exact evidence and authority are in Guards and Authority dispositions. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emitted: E228.

Pre: RevisionMatches

### M50_T33

Event: E222 with the same run and sequence. Actor: Board command. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: Return the recorded result; no second dispatch. Emitted: none.

Pre: RevisionMatches

### M50_T34

Event: E228 recovery. Actor: Observation supervisor. Guard: interrupted run; no terminal result committed; exact evidence and authority are in Guards and Authority dispositions. Effects: Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery. Emitted: E228.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Requested | Initial. Meaning and obligations defined by Transition decisions. |
| CacheLookup | Meaning and obligations defined by Transition decisions. |
| Deferred | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| FreshHit | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Miss | Meaning and obligations defined by Transition decisions. |
| Expired | Meaning and obligations defined by Transition decisions. |
| Invalidated | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Admission | Meaning and obligations defined by Transition decisions. |
| Admitted | Meaning and obligations defined by Transition decisions. |
| Held | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Fetching | Meaning and obligations defined by Transition decisions. |
| TimedOut | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Incomplete | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Publishing | Meaning and obligations defined by Transition decisions. |
| Fresh | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Requested | Requested | M50_T01 | RevisionMatches | |
| Requested | Failed | M50_T02 | RevisionMatches | |
| Requested | CacheLookup | M50_T03 | RevisionMatches | |
| Requested | Deferred | M50_T04 | RevisionMatches | |
| CacheLookup | FreshHit | M50_T05 | RevisionMatches | |
| CacheLookup | Miss | M50_T06 | RevisionMatches | |
| CacheLookup | Expired | M50_T07 | RevisionMatches | |
| CacheLookup | Invalidated | M50_T08 | RevisionMatches | |
| CacheLookup | Failed | M50_T09 | RevisionMatches | |
| Miss | Admission | M50_T10 | RevisionMatches | |
| Expired | Admission | M50_T10 | RevisionMatches | |
| Invalidated | Admission | M50_T10 | RevisionMatches | |
| Miss | Deferred | M50_T11 | RevisionMatches | |
| Expired | Deferred | M50_T11 | RevisionMatches | |
| Invalidated | Deferred | M50_T11 | RevisionMatches | |
| Admission | FreshHit | M50_T12 | RevisionMatches | |
| Admission | Admitted | M50_T13 | RevisionMatches | |
| Admission | Held | M50_T14 | RevisionMatches | |
| Admission | Deferred | M50_T15 | RevisionMatches | |
| Admission | Deferred | M50_T16 | RevisionMatches | |
| Admitted | Fetching | M50_T17 | RevisionMatches | |
| Admitted | TimedOut | M50_T18 | RevisionMatches | |
| Fetching | Fetching | M50_T19 | RevisionMatches | |
| Fetching | Validating | M50_T20 | RevisionMatches | |
| Fetching | TimedOut | M50_T21 | RevisionMatches | |
| Fetching | Incomplete | M50_T22 | RevisionMatches | |
| Fetching | Failed | M50_T23 | RevisionMatches | |
| Fetching | Deferred | M50_T24 | RevisionMatches | |
| Fetching | Held | M50_T25 | RevisionMatches | |
| Validating | Publishing | M50_T26 | RevisionMatches | |
| Validating | Incomplete | M50_T27 | RevisionMatches | |
| Validating | Failed | M50_T28 | RevisionMatches | |
| Publishing | Fresh | M50_T29 | RevisionMatches | |
| Publishing | Fresh | M50_T30 | RevisionMatches | |
| Publishing | Failed | M50_T31 | RevisionMatches | |
| Requested | Failed | M50_T32 | RevisionMatches | |
| CacheLookup | Failed | M50_T32 | RevisionMatches | |
| Miss | Failed | M50_T32 | RevisionMatches | |
| Expired | Failed | M50_T32 | RevisionMatches | |
| Invalidated | Failed | M50_T32 | RevisionMatches | |
| Admission | Failed | M50_T32 | RevisionMatches | |
| Admitted | Failed | M50_T32 | RevisionMatches | |
| Fetching | Failed | M50_T32 | RevisionMatches | |
| Validating | Failed | M50_T32 | RevisionMatches | |
| Publishing | Failed | M50_T32 | RevisionMatches | |
| Deferred | Deferred | M50_T33 | RevisionMatches | |
| FreshHit | FreshHit | M50_T33 | RevisionMatches | |
| Failed | Failed | M50_T33 | RevisionMatches | |
| Held | Held | M50_T33 | RevisionMatches | |
| TimedOut | TimedOut | M50_T33 | RevisionMatches | |
| Incomplete | Incomplete | M50_T33 | RevisionMatches | |
| Fresh | Fresh | M50_T33 | RevisionMatches | |
| Validating | Failed | M50_T34 | RevisionMatches | |
| Publishing | Failed | M50_T34 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 34 decision rows, 17 states and 54 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
