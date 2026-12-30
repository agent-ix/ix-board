---
id: M53
title: "Request reservation and settlement"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E232
    type: raises
  - target: ix://agent-ix/ix-board/E233
    type: raises
  - target: ix://agent-ix/ix-board/E229
    type: raises
  - target: ix://agent-ix/ix-board/E224
    type: raises
  - target: ix://agent-ix/ix-board/E442
    type: raises
  - target: ix://agent-ix/ix-board/E231
    type: raises
  - target: ix://agent-ix/ix-board/E235
    type: raises
  - target: ix://agent-ix/ix-board/E234
    type: raises
---
# M53. Request reservation and settlement

New SPEC for SWM-1563. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board source admission. **Subject:** one physical provider request, identified by source run ID, attempt sequence and page. **Spec home:** `ix-board/spec/machines/request-reservation/`. **Initial:** Proposed. **Terminal:** Settled, Refused, Deferred, Expired.

```mermaid
stateDiagram-v2
    [*] --> Proposed
    Proposed --> Reserved: E232
    Proposed --> Refused: E233
    Proposed --> Deferred: E229
    Reserved --> Dispatched: E224
    Reserved --> Expired: E442
    Dispatched --> Answered: E225
    Dispatched --> Answered: E228 with response
    Dispatched --> Uncertain: E228 no response
    Answered --> Settled: E234
    Uncertain --> Settled: E234 conservative
    Settled --> [*]
    Refused --> [*]
    Deferred --> [*]
    Expired --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M53-T01 | (none) | E222 `source.requested` (per request or page) | Source layer | G53.1 | Proposed | Compute cost estimate per dimension | none |
| M53-T02 | Proposed | E232 `quota.reserved` | Quota gate | G53.2, G53.3 for every applicable dimension | Reserved | One SQLite transaction: decrement run budget, insert reservation; for the shared production credential also an atomic Redis reservation keyed by quota identity, dimension, reset generation (T1 8.5) | E232 |
| M53-T03 | Proposed | E233 `quota.held` | Quota gate | G53.3 false for any dimension | Refused | Record hold reason and retry time; nothing dispatched | E233 |
| M53-T04 | Proposed | E229 `source.deferred` | Budget controller | G53.2 false (command ceiling or run deadline) | Deferred | Record `CommandLimit`; unfinished work retained | E229 |
| M53-T05 | Proposed | E229 | Quota gate | cross-host reservation store unavailable and caller is background | Deferred | All shared-production-credential callers defer until D082 approval; an unavailable shared store grants no local bypass | E229 |
| M53-T06 | Reserved | E224 `source.fetch_started` | Source adapter | G53.4 | Dispatched | Send once; record dispatch time separately from reservation time | E224 |
| M53-T07 | Reserved | E442 `quota.reservation_expired` | Reservation clock or run end | not dispatched by the run deadline, or run cancelled | Expired | Return the full reservation to the budget and the quota dimension | E442 |
| M53-T08 | Dispatched | E225 `source.page_received` | Provider adapter | response received (success or 304) | Answered | Record actual complexity and server evidence | E231 |
| M53-T09 | Dispatched | E228 `source.failed` | Provider adapter | an HTTP or GraphQL error response was received | Answered | A failed attempt still costs its request | E231 where headers exist; E235 on a rate limit |
| M53-T10 | Dispatched | E228 | Source adapter | no response: timeout, connection loss, process crash recovery | Uncertain | Keep the reservation charged | none |
| M53-T11 | Answered | E234 `quota.settled` | Quota gate | none | Settled | Replace estimate with actual cost; release any excess | E234 |
| M53-T12 | Uncertain | E234 | Quota gate | later server evidence (E231) or window change (E236) accounts for the request | Settled | Settle at the full estimated cost; never refund an uncertain request | E234 |
| M53-T13 | Uncertain | E236 `quota.window_changed` | Quota clock | reset generation changed | Settled | Drop the charge with the old window; record as uncertain in `source_attempts` | E234 |
| M53-T14 | Reserved, Dispatched | E224 repeated for the same reservation | Source adapter | duplicate dispatch attempt | unchanged | Refused; a retry needs a new reservation | none |
| M53-T15 | Reserved | process crash between reservation and dispatch, found at next start | Quota gate recovery | reservation older than its run's deadline, no dispatch record | Expired | as T07 | E442 |
| M53-T16 | Dispatched | process crash after dispatch, found at next start | Quota gate recovery | dispatch record, no completion record | Uncertain | as T10 | none |

Mutations (purpose Mutation) use the same rows. A lost mutation response is Uncertain here and `CommitUnknown` in M31; this machine never repeats the request.

| M53-T17 | Proposed | E229 policy missing | Quota gate | D082/D083 required approval absent or unknown | Deferred | No shared-credential spend, including operator bypass; name missing policy | E229 |
| M53-T18 | any terminal | E234 repeated | Quota gate | exact settlement identity and content already recorded | unchanged | Return recorded settlement; no second refund | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G53.1 | The request belongs to a declared operation of the run's command contract | Command contract registry | Refuse |
| G53.2 | The run has a remaining permit for this source and remaining time | `RunBudget`, shared by all workers and client instances of the run | No permit |
| G53.3 | M52 admits the caller class for the dimension | M52 state and stored evidence | Hold with `EvidenceUnavailable` |
| G53.4 | The reservation is unspent and its run is live | Reservation row | Do not dispatch |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Reservation lifetime (bounded by the run deadline) | M53 | E442 |
| Cross-host background reservation lifetime in Redis | M53 | E442 |

## Behavioral invariants

1. One reservation authorises at most one dispatch.
2. Cache hits consume no reservation; refusals before dispatch are recorded separately from sends.
3. Constructing a second client inside a run cannot reset the run's budget.
4. Settlement is conservative: an uncertain request stays charged.
5. A `source_runs` row exists for every run, including one that sent nothing.

## Existing code

| Code | Disposition |
|---|---|
| Transactional SQLite reservations, response settlement, `linear_request_events` | Kept; extended with run identity, dispatch and completion records |
| Reservation-time-only event write | Changed: dispatch and completion recorded separately |
| Unbounded `.output()` on `gh` and uncounted child-process requests | Removed |
| `request_runs` | Becomes `source_runs`, `source_attempts` |

## Checks

- Reachable: Proposed T01; Reserved T02; Dispatched T06; Answered T08; Uncertain T10; Settled T11; Refused T03; Deferred T04; Expired T07.
- Exits: Proposed (T02 to T05), Reserved (T06, T07), Dispatched (T08 to T10), Answered (T11), Uncertain (T12, T13).
- T3 lists E222, E224 to E230, E231 to E236. Used: E222, E224, E225, E228, E229, E231 to E236. Not used: E226 `source.validated`, E227 `source.published`, E230 `cache.invalidated`; they concern the reading and the cache, not a physical request, and should be dropped from this machine's list.
- New: E442.



## Authority dispositions

D082 and D083 remain OWNER decisions. T02's shared-production-credential Redis step is unavailable until approval identifies credential scope and atomic store authority. T05 does not authorize an operator bypass of an undecided cross-host rule: all callers for that shared credential defer pending the ruling; store failure is not a grant. Independently scoped credentials may reserve only under a verified local policy that proves no shared-production pool is used. D086 leaves mutation success to M31.

## Input and output closure

Catalogue events named in rows: E222, E224, E225, E228, E229, E231, E232, E233, E234, E235, E236, E442. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| attempt_sequence | Integer | 0..1 | min: 0 |
| page | Integer | 0..1 | min: 0 |
| quota_identity | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| reservation | String | 0..1 |  |
| estimated_cost | Integer | 0..1 | min: 0 |
| actual_cost | Integer | 0..1 | min: 0 |
| dispatch_at | Timestamp | 0..1 |  |
| completion_at | Timestamp | 0..1 |  |
| settlement_kind | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M53_T01

Event: E222 `source.requested` (per request or page). Actor: Source layer. Guard: G53.1; exact evidence and authority are in Guards and Authority dispositions. Effects: Compute cost estimate per dimension. Emitted: none.

Pre: RevisionMatches

### M53_T02

Event: E232 `quota.reserved`. Actor: Quota gate. Guard: G53.2, G53.3 for every applicable dimension; exact evidence and authority are in Guards and Authority dispositions. Effects: One SQLite transaction: decrement run budget, insert reservation; for the shared production credential also an atomic Redis reservation keyed by quota identity, dimension, reset generation (T1 8.5). Emitted: E232.

Pre: RevisionMatches

### M53_T03

Event: E233 `quota.held`. Actor: Quota gate. Guard: G53.3 false for any dimension; exact evidence and authority are in Guards and Authority dispositions. Effects: Record hold reason and retry time; nothing dispatched. Emitted: E233.

Pre: RevisionMatches

### M53_T04

Event: E229 `source.deferred`. Actor: Budget controller. Guard: G53.2 false (command ceiling or run deadline); exact evidence and authority are in Guards and Authority dispositions. Effects: Record `CommandLimit`; unfinished work retained. Emitted: E229.

Pre: RevisionMatches

### M53_T05

Event: E229. Actor: Quota gate. Guard: cross-host reservation store unavailable and caller is background; exact evidence and authority are in Guards and Authority dispositions. Effects: All shared-production-credential callers defer until D082 approval; an unavailable shared store grants no local bypass. Emitted: E229.

Pre: RevisionMatches

### M53_T06

Event: E224 `source.fetch_started`. Actor: Source adapter. Guard: G53.4; exact evidence and authority are in Guards and Authority dispositions. Effects: Send once; record dispatch time separately from reservation time. Emitted: E224.

Pre: RevisionMatches

### M53_T07

Event: E442 `quota.reservation_expired`. Actor: Reservation clock or run end. Guard: not dispatched by the run deadline, or run cancelled; exact evidence and authority are in Guards and Authority dispositions. Effects: Return the full reservation to the budget and the quota dimension. Emitted: E442.

Pre: RevisionMatches

### M53_T08

Event: E225 `source.page_received`. Actor: Provider adapter. Guard: response received (success or 304); exact evidence and authority are in Guards and Authority dispositions. Effects: Record actual complexity and server evidence. Emitted: E231.

Pre: RevisionMatches

### M53_T09

Event: E228 `source.failed`. Actor: Provider adapter. Guard: an HTTP or GraphQL error response was received; exact evidence and authority are in Guards and Authority dispositions. Effects: A failed attempt still costs its request. Emitted: E231 where headers exist; E235 on a rate limit.

Pre: RevisionMatches

### M53_T10

Event: E228. Actor: Source adapter. Guard: no response: timeout, connection loss, process crash recovery; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep the reservation charged. Emitted: none.

Pre: RevisionMatches

### M53_T11

Event: E234 `quota.settled`. Actor: Quota gate. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Replace estimate with actual cost; release any excess. Emitted: E234.

Pre: RevisionMatches

### M53_T12

Event: E234. Actor: Quota gate. Guard: later server evidence (E231) or window change (E236) accounts for the request; exact evidence and authority are in Guards and Authority dispositions. Effects: Settle at the full estimated cost; never refund an uncertain request. Emitted: E234.

Pre: RevisionMatches

### M53_T13

Event: E236 `quota.window_changed`. Actor: Quota clock. Guard: reset generation changed; exact evidence and authority are in Guards and Authority dispositions. Effects: Drop the charge with the old window; record as uncertain in `source_attempts`. Emitted: E234.

Pre: RevisionMatches

### M53_T14

Event: E224 repeated for the same reservation. Actor: Source adapter. Guard: duplicate dispatch attempt; exact evidence and authority are in Guards and Authority dispositions. Effects: Refused; a retry needs a new reservation. Emitted: none.

Pre: RevisionMatches

### M53_T15

Event: process crash between reservation and dispatch, found at next start. Actor: Quota gate recovery. Guard: reservation older than its run's deadline, no dispatch record; exact evidence and authority are in Guards and Authority dispositions. Effects: as T07. Emitted: E442.

Pre: RevisionMatches

### M53_T16

Event: process crash after dispatch, found at next start. Actor: Quota gate recovery. Guard: dispatch record, no completion record; exact evidence and authority are in Guards and Authority dispositions. Effects: as T10. Emitted: none.

Pre: RevisionMatches

### M53_T17

Event: E229 policy missing. Actor: Quota gate. Guard: D082/D083 required approval absent or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: No shared-credential spend, including operator bypass; name missing policy. Emitted: E229.

Pre: RevisionMatches

### M53_T18

Event: E234 repeated. Actor: Quota gate. Guard: exact settlement identity and content already recorded; exact evidence and authority are in Guards and Authority dispositions. Effects: Return recorded settlement; no second refund. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Proposed | Initial. Meaning and obligations defined by Transition decisions. |
| Reserved | Meaning and obligations defined by Transition decisions. |
| Refused | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Deferred | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Dispatched | Meaning and obligations defined by Transition decisions. |
| Expired | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Answered | Meaning and obligations defined by Transition decisions. |
| Uncertain | Meaning and obligations defined by Transition decisions. |
| Settled | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Proposed | M53_T01 | RevisionMatches | |
| Proposed | Reserved | M53_T02 | RevisionMatches | |
| Proposed | Refused | M53_T03 | RevisionMatches | |
| Proposed | Deferred | M53_T04 | RevisionMatches | |
| Proposed | Deferred | M53_T05 | RevisionMatches | |
| Reserved | Dispatched | M53_T06 | RevisionMatches | |
| Reserved | Expired | M53_T07 | RevisionMatches | |
| Dispatched | Answered | M53_T08 | RevisionMatches | |
| Dispatched | Answered | M53_T09 | RevisionMatches | |
| Dispatched | Uncertain | M53_T10 | RevisionMatches | |
| Answered | Settled | M53_T11 | RevisionMatches | |
| Uncertain | Settled | M53_T12 | RevisionMatches | |
| Uncertain | Settled | M53_T13 | RevisionMatches | |
| Reserved | Reserved | M53_T14 | RevisionMatches | |
| Dispatched | Dispatched | M53_T14 | RevisionMatches | |
| Reserved | Expired | M53_T15 | RevisionMatches | |
| Dispatched | Uncertain | M53_T16 | RevisionMatches | |
| Proposed | Deferred | M53_T17 | RevisionMatches | |
| Refused | Refused | M53_T18 | RevisionMatches | |
| Deferred | Deferred | M53_T18 | RevisionMatches | |
| Expired | Expired | M53_T18 | RevisionMatches | |
| Settled | Settled | M53_T18 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 18 decision rows, 9 states and 22 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
