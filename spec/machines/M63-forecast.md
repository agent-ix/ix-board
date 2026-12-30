---
id: M63
title: "Forecast"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E240
    type: raises
---
# M63. Forecast

New SPEC for SWM-1619. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- Owner: Board factory analysis. Normative business definition: this repository artifact.
- Subject: one issued forecast of a plan, or one operation forecast (same machine, a `kind` field tells them apart). Identity: `forecast_id` issued by the Board forecast controller; it pins the plan revision (identity 2).
- Spec home: `ix-board/spec/machines/forecast/`.
- Initial state: Issued (the record is created by E257).
- Terminal states: Matured, Voided.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Issued: E257 forecast.issued
    Issued --> PartlyMatured: E480 item ended, some remain
    PartlyMatured --> PartlyMatured: E480 item ended, some remain
    Issued --> Matured: E258 all items ended
    PartlyMatured --> Matured: E258 all items ended
    Issued --> Voided: E259 voided
    PartlyMatured --> Voided: E259 voided
    Matured --> [*]
    Voided --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M63-T01 | (none) | E257 `forecast.issued` | Board forecast controller | G63-1, G63-2, G63-3 | Issued | Write the forecast record with its population, ranges, baseline and pinned plan revision | E240 |
| M63-T02 | (none) | E257 | Board forecast controller | G63-1 or G63-2 or G63-3 false | (none) | Refuse; record the refusal and the false guard | none |
| M63-T03 | Issued | E480 `forecast.item_ended` | Board outcome observer | G63-4, G63-5, not G63-6 | PartlyMatured | Raise `items_ended`; store the item's actual finish | E240 |
| M63-T04 | PartlyMatured | E480 | Board outcome observer | G63-4, G63-5, not G63-6 | PartlyMatured | Raise `items_ended`; store the actual finish | E240 |
| M63-T05 | Issued | E258 `forecast.matured` | Board outcome observer | G63-4, G63-6, G63-7 | Matured | Store actual outcomes; mark the forecast ready for scoring | E240 |
| M63-T06 | PartlyMatured | E258 | Board outcome observer | G63-4, G63-6, G63-7 | Matured | Same | E240 |
| M63-T07 | Issued | E259 `forecast.voided` | Board forecast controller | G63-8 | Voided | Store the voiding evidence; exclude the forecast from scoring | E240 |
| M63-T08 | PartlyMatured | E259 | Board forecast controller | G63-8 | Voided | Same; the items that already ended keep their recorded actuals | E240 |
| M63-T09 | Issued, PartlyMatured | E480 or E258 | Board outcome observer | G63-4 false (item not in the population) | same | Refuse; record a conflict | E003 |
| M63-T10 | Issued, PartlyMatured | E480 or E258 | Board outcome observer | G63-5 or G63-7 unknown (final state not verified, journal gap) | same | No move; record the missing fact and its owner | none |
| M63-T11 | Issued, PartlyMatured | E259 | Board forecast controller | G63-8 false or unknown | same | Refuse; record why | none |
| M63-T12 | Issued, PartlyMatured | E481 `forecast.horizon_elapsed` | Board forecast clock | none | same | No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast | none |
| M63-T13 | Issued, PartlyMatured | E257 with the same `forecast_id` and different content | Board forecast controller | none | same | Refuse. An issued forecast is never changed; a re-plan issues a new forecast | E003 |
| M63-T14 | any | any event already processed | any | duplicate `event_id` | same | None | none |
| M63-T15 | Matured, Voided | E480, E258, E259, E481 | any | none | same | Refuse the move; keep the event as late evidence | none |
| M63-T16 | any | E241 `journal.replay_completed` | Board factory journal | replayed state equals stored state | same | None. If it differs, open a divergence (M32) and keep the stored state until reconciled | E211 on difference |

| M63-T17 | Issued, PartlyMatured | E480 cancelled item | Board outcome observer | item in population; committed cancellation; others remain | PartlyMatured | Record ended/cancelled once; exclude cancelled item from score; preserve other ranges | E240 |
| M63-T18 | Issued, PartlyMatured | E228 interrupted observer | Forecast recovery | observer run ended | same | Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G63-1 stable population | The forecast names at least one item, each a batch or ticket of the pinned plan revision | Board plan (M04), committed revision | Refuse issue |
| G63-2 horizon identified | A horizon and a range or a stated reason exist for every item | The forecast payload | Refuse issue |
| G63-3 baseline present | The history the range was computed from is referenced | Factory journal interval | Refuse issue |
| G63-4 item belongs | The item is in the forecast's population | Forecast record | No move, conflict |
| G63-5 final state verified | The item's Change or Batch is in a terminal state by a committed process move | M06 or M43 record in the journal | No move |
| G63-6 all ended | `items_ended` after the move equals `items` | Forecast record | No move |
| G63-7 outcome coverage | An actual finish is stored for every item that ended by delivery | Journal | No move |
| G63-8 voiding condition | Every item was cancelled, or the pinned plan revision was superseded in a way the forecast declares as voiding | M04 and M06 records | Refuse |

Normative guard on every move: `items_ended <= items`.

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Forecast horizon | Board forecast controller | E481. No state change |

## Behavioral invariants

1. An issued forecast's population, ranges and baseline never change.
2. `items_ended <= items`.
3. A forecast is scored only from Matured; a Voided forecast is never scored.
4. The state equals the fold of the journal events for that `forecast_id`.

## Existing code

| Existing | Disposition |
|---|---|
| kb `Forecast lifecycle` operations `item_ended`, `all_ended`, `void` | Kept: T03/T04, T05/T06, T07/T08 |
| Board fold producing `factory.forecast_voided`, and `plan.moved` final as the item-ended source (audit 01 row Forecast) | Kept as producers; named E259 and E480/E258 here. Old kinds stay in the versioned decoder (T3 6.14 item 7) |
| Forecast, score, goals, compare (audit 02) | Kept as calculations over Matured forecasts. Scoring is not a state |
| Audit finding "no actor, command or stop owner" | Changed: issue is by the Board forecast controller on E029 `plan.committed` or E031 `plan.revised`, or on the coordinator's weekly round; see open point 1 |

## Checks

- Reachable: Issued (T01); PartlyMatured (T03); Matured (T05 or T03 then T06); Voided (T07 or T08).
- Exits: Issued has T03, T05, T07; PartlyMatured has T04, T06, T08.
- T3 events E257, E258, E259 all used.
- Missing from the catalogue: an event for one item ending (E480) and the horizon clock (E481).

## Changes to T3's register

None to states. Two events added.



## Authority dispositions

D099: every E029 plan.committed/E031 plan.revised initiates one forecast keyed by program, committed plan revision and forecast kind. A repeated trigger returns the same immutable issue. D100: partial cancellation marks only those items ended/cancelled and excludes them from scoring; it does not void the remaining forecast. Void requires all cancelled or the declared supersession condition. The model here is normative; KB descriptions do not supply guards.

## Input and output closure

Catalogue events named in rows: E003, E211, E228, E240, E241, E257, E258, E259, E480, E481. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| forecast | String | 0..1 |  |
| forecast_kind | String | 0..1 |  |
| plan_revision | String | 0..1 |  |
| population | String | 0..1 |  |
| baseline_reference | String | 0..1 |  |
| horizon | Timestamp | 0..1 |  |
| ranges | JsonObject | 0..1 |  |
| ended_items | JsonObject | 0..1 |  |
| cancelled_items | JsonObject | 0..1 |  |
| items | Integer | 0..1 | min: 0 |
| items_ended | Integer | 0..1 | min: 0 |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M63_T01

Event: E257 `forecast.issued`. Actor: Board forecast controller. Guard: G63-1, G63-2, G63-3; exact evidence and authority are in Guards and Authority dispositions. Effects: Write the forecast record with its population, ranges, baseline and pinned plan revision. Emitted: E240.

Pre: RevisionMatches

### M63_T02

Event: E257. Actor: Board forecast controller. Guard: G63-1 or G63-2 or G63-3 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; record the refusal and the false guard. Emitted: none.

Pre: RevisionMatches

### M63_T03

Event: E480 `forecast.item_ended`. Actor: Board outcome observer. Guard: G63-4, G63-5, not G63-6; exact evidence and authority are in Guards and Authority dispositions. Effects: Raise `items_ended`; store the item's actual finish. Emitted: E240.

Pre: RevisionMatches

### M63_T04

Event: E480. Actor: Board outcome observer. Guard: G63-4, G63-5, not G63-6; exact evidence and authority are in Guards and Authority dispositions. Effects: Raise `items_ended`; store the actual finish. Emitted: E240.

Pre: RevisionMatches

### M63_T05

Event: E258 `forecast.matured`. Actor: Board outcome observer. Guard: G63-4, G63-6, G63-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Store actual outcomes; mark the forecast ready for scoring. Emitted: E240.

Pre: RevisionMatches

### M63_T06

Event: E258. Actor: Board outcome observer. Guard: G63-4, G63-6, G63-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Same. Emitted: E240.

Pre: RevisionMatches

### M63_T07

Event: E259 `forecast.voided`. Actor: Board forecast controller. Guard: G63-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Store the voiding evidence; exclude the forecast from scoring. Emitted: E240.

Pre: RevisionMatches

### M63_T08

Event: E259. Actor: Board forecast controller. Guard: G63-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Same; the items that already ended keep their recorded actuals. Emitted: E240.

Pre: RevisionMatches

### M63_T09

Event: E480 or E258. Actor: Board outcome observer. Guard: G63-4 false (item not in the population); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; record a conflict. Emitted: E003.

Pre: RevisionMatches

### M63_T10

Event: E480 or E258. Actor: Board outcome observer. Guard: G63-5 or G63-7 unknown (final state not verified, journal gap); exact evidence and authority are in Guards and Authority dispositions. Effects: No move; record the missing fact and its owner. Emitted: none.

Pre: RevisionMatches

### M63_T11

Event: E259. Actor: Board forecast controller. Guard: G63-8 false or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; record why. Emitted: none.

Pre: RevisionMatches

### M63_T12

Event: E481 `forecast.horizon_elapsed`. Actor: Board forecast clock. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: No move. The miss is a measurement input for M64 and M66; it does not mature or void the forecast. Emitted: none.

Pre: RevisionMatches

### M63_T13

Event: E257 with the same `forecast_id` and different content. Actor: Board forecast controller. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse. An issued forecast is never changed; a re-plan issues a new forecast. Emitted: E003.

Pre: RevisionMatches

### M63_T14

Event: any event already processed. Actor: any. Guard: duplicate `event_id`; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: none.

Pre: RevisionMatches

### M63_T15

Event: E480, E258, E259, E481. Actor: any. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse the move; keep the event as late evidence. Emitted: none.

Pre: RevisionMatches

### M63_T16

Event: E241 `journal.replay_completed`. Actor: Board factory journal. Guard: replayed state equals stored state; exact evidence and authority are in Guards and Authority dispositions. Effects: None. If it differs, open a divergence (M32) and keep the stored state until reconciled. Emitted: E211 on difference.

Pre: RevisionMatches

### M63_T17

Event: E480 cancelled item. Actor: Board outcome observer. Guard: item in population; committed cancellation; others remain; exact evidence and authority are in Guards and Authority dispositions. Effects: Record ended/cancelled once; exclude cancelled item from score; preserve other ranges. Emitted: E240.

Pre: RevisionMatches

### M63_T18

Event: E228 interrupted observer. Actor: Forecast recovery. Guard: observer run ended; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep immutable issue and committed item outcomes; resume from last journal cut; no invented finish. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Issued | Initial. Meaning and obligations defined by Transition decisions. |
| PartlyMatured | Meaning and obligations defined by Transition decisions. |
| Matured | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Voided | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Issued | Issued | M63_T01 | RevisionMatches | |
| Issued | PartlyMatured | M63_T03 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T04 | RevisionMatches | |
| Issued | Matured | M63_T05 | RevisionMatches | |
| PartlyMatured | Matured | M63_T06 | RevisionMatches | |
| Issued | Voided | M63_T07 | RevisionMatches | |
| PartlyMatured | Voided | M63_T08 | RevisionMatches | |
| Issued | Issued | M63_T09 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T09 | RevisionMatches | |
| Issued | Issued | M63_T10 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T10 | RevisionMatches | |
| Issued | Issued | M63_T11 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T11 | RevisionMatches | |
| Issued | Issued | M63_T12 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T12 | RevisionMatches | |
| Issued | Issued | M63_T13 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T13 | RevisionMatches | |
| Issued | Issued | M63_T14 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T14 | RevisionMatches | |
| Matured | Matured | M63_T14 | RevisionMatches | |
| Voided | Voided | M63_T14 | RevisionMatches | |
| Matured | Matured | M63_T15 | RevisionMatches | |
| Voided | Voided | M63_T15 | RevisionMatches | |
| Issued | Issued | M63_T16 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T16 | RevisionMatches | |
| Matured | Matured | M63_T16 | RevisionMatches | |
| Voided | Voided | M63_T16 | RevisionMatches | |
| Issued | PartlyMatured | M63_T17 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T17 | RevisionMatches | |
| Issued | Issued | M63_T18 | RevisionMatches | |
| PartlyMatured | PartlyMatured | M63_T18 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 18 decision rows, 4 states and 31 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
