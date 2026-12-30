---
id: M64
title: "Measurement and publishing"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E240
    type: raises
---
# M64. Measurement and publishing

New SPEC for SWM-1618. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- Owner: each measurement producer for its own series (ix-build metrics and capacity samples, relay OTLP push and fleet collector, `ix-team-exporter`, Board saturation collector, trace extraction, session cost, review statistics). Board owns the analytical projections.
- Subject: one series for one publication period. Identity: series id plus period, with the run id of M57 (identity 33 for source runs where a provider is read).
- Spec home: the producer's repository, `spec/machines/measurement/`; the shared table is defined once in `ix-board/spec/machines/measurement/` and referenced.
- Initial state: Scheduled.
- Terminal states for the period: Published then Expired, Failed, Expired.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Scheduled: E243 schedule.declared
    Scheduled --> Collecting: E246 run started or E079 discovery started
    Collecting --> Collecting: E260, E080, E254, E256 sample accepted
    Collecting --> Complete: E482 or E083, full coverage
    Collecting --> Partial: E482 or E083, incomplete coverage
    Collecting --> Failed: E247 run failed
    Complete --> Publishing: E483
    Partial --> Publishing: E483
    Publishing --> Published: E261
    Publishing --> Failed: E484 certain failure
    Published --> Expired: E262
    Complete --> Expired: E262
    Partial --> Expired: E262
    Scheduled --> Expired: E262
    Failed --> [*]
    Expired --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M64-T01 | (none) | E243 `schedule.declared` | Service or program owner | G64-1 | Scheduled | Register the series, its source, period and freshness limit | none |
| M64-T02 | Scheduled | E246 `schedule.started` | Scheduled worker | G64-2 | Collecting | Open the period's sample set under the run id | none |
| M64-T03 | Scheduled | E079 `capacity.discovery_started` | Capacity controller | G64-2 | Collecting | Same, for a capacity campaign | none |
| M64-T04 | Collecting | E260 `measurement.collected`, E080 `capacity.sampled`, E254 `probe.finished`, E256 `cache.publication_finished` | Exporter, host metrics producer, probe worker, cache publisher | G64-3, G64-4 | Collecting | Append the samples | none |
| M64-T05 | Collecting | same four | same | G64-3 or G64-4 false | Collecting | Refuse the samples; count the refusal in coverage | E003 |
| M64-T06 | Collecting | same four | same | G64-4 unknown (no usable timestamp) | Collecting | Do not append; record a coverage gap | none |
| M64-T07 | Collecting | E482 `measurement.period_closed`, or E083 `capacity.discovery_ended` | Measurement producer, capacity controller | G64-5 true | Complete | Seal the sample set | none |
| M64-T08 | Collecting | E482 or E083 | same | G64-5 false | Partial | Seal the sample set with its named gaps | none |
| M64-T09 | Collecting | E247 `schedule.finished`, result failed | Scheduled worker | none | Failed | Keep any samples as evidence, not as a result | none |
| M64-T10 | Collecting | E247, result success, no E482 seen | Scheduled worker | G64-5 evaluated now | Complete or Partial | Seal as T07 or T08 | none |
| M64-T11 | Scheduled, Collecting | E248 `schedule.overdue` | Scheduler | none | same | No move. M14 opens the intervention for the series owner | none |
| M64-T12 | Complete | E483 `measurement.publication_started` | Publisher | G64-6 | Publishing | Reserve the publication attempt | none |
| M64-T13 | Partial | E483 | Publisher | G64-6, G64-7 | Publishing | Reserve the attempt; the output carries the coverage label | none |
| M64-T14 | Publishing | E261 `measurement.published` | Publisher | G64-8 | Published | Record the publication evidence | E240 |
| M64-T15 | Publishing | E484 `measurement.publication_failed`, certain | Publisher | none | Failed | Record the cause; the sealed samples stay available for a new attempt identity | none |
| M64-T16 | Publishing | E484, uncertain | Publisher | none | Publishing | Read the target back. Then T14 or T15. No second write before the readback | none |
| M64-T17 | Published | E262 `measurement.expired` | Measurement clock | none | Expired | Mark the period no longer current; the data stays readable as history | none |
| M64-T18 | Scheduled, Complete, Partial | E262 | Measurement clock | none | Expired | Record that the period was never published | none |
| M64-T19 | Collecting, Publishing | E262 | Measurement clock | none | same | No move; the run still owns the period. The reading shows as stale to consumers (M65) | none |
| M64-T20 | any non-terminal | E081 `capacity.changed`, E082 `capacity.overload_detected`, E253 `probe.started`, E255 `cache.publication_requested`, E244, E245 | their producers | none | same | Annotate the series; no state change. E244 and E245 move M57, not this machine | none |
| M64-T21 | Collecting | E246 with the same run id after a collector restart | Scheduled worker | G64-2 | Collecting | Resume the same sample set | none |
| M64-T22 | any | E246 or E245 from a second run for the same period while one is live | Scheduled worker | none | same | Refuse; M57's claim is exclusive | none |
| M64-T23 | Failed, Expired | any sample or publication event | any | none | same | Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period | none |
| M64-T24 | any | any event already processed | any | duplicate | same | None | none |

| M64-T25 | Scheduled, Collecting, Complete, Partial | E247 cancelled | Scheduled worker | exact run claim; explicit cancellation | Failed | Preserve samples as evidence; record cancelled cause; new attempt needs new run identity | none |
| M64-T26 | Publishing | E247 interrupted | Scheduled worker recovery | publication outcome unknown | Publishing | Read target by publication identity before any rewrite; never infer absent from timeout | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G64-1 declared source | The series names its producer, source, labels, period and freshness limit | The producer's schedule declaration | Refuse |
| G64-2 run owns the period | The run holds M57's exclusive claim for this job and period | M57 record | Refuse |
| G64-3 series identity | Sample labels match the declared series | Declaration | Refuse sample |
| G64-4 valid sample time | The sample has a producer timestamp inside the period | The sample | Do not append; gap recorded |
| G64-5 coverage | Every declared source and host reported for the period | Sample set against the declaration | Treated as false: Partial |
| G64-6 sealed | The sample set is sealed and unchanged since | Sample set revision | Refuse |
| G64-7 partial labelled | The published form states the coverage and gaps | Publication payload | Refuse |
| G64-8 publication readback | The target holds the period's data (Prometheus series, kb page, panel feed, file) | Read from the target | Stay Publishing |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Period end | Measurement producer | E482 |
| Freshness limit of a series | Measurement clock of the producer | E262 |
| Run deadline | M57 scheduler | E248 (no move here) |

## Behavioral invariants

1. A published figure names its series, period, coverage and the time it was collected.
2. A Partial period is never published as complete.
3. One run owns a period's collection at a time.
4. A measurement never moves a case. Consumers (M13 capacity, M65 views, M66 improvement) read it as evidence.

## Existing code

| Existing | Disposition |
|---|---|
| ix-build metrics, events and capacity samples; sizing and memory history | Kept as producers (E080, E260) |
| Relay OTLP push and fleet collector (audit 03 row 37) | Kept; it has no state today. It gains the period, coverage and publication outcome |
| `ix-team-exporter`, team metrics, review statistics, session cost, retro cost and delta | Kept as series producers |
| Board saturation collector, trace extraction, flow reports | Kept; registered as declared schedules (T3 9.7). Audit 04 lists them failing or exiting 1 today with nothing recording it; here that is E247 failed or E248, visible per period |
| Scheduled display publishers (`ix-display-flow`, `-flow-feed`, `-round`) | Kept as publishers (E483, E261, E484) |
| Block-reason sets in ix-build `config.rs` and `metrics.rs` | One declared enumeration (T3 10.4); outside this machine |

No implemented transition list exists in the audits for these parts: they are "criteria only" or "none".

## Checks

- Reachable: Scheduled (T01); Collecting (T02, T03); Complete (T07); Partial (T08); Publishing (T12, T13); Published (T14); Failed (T09, T15); Expired (T17, T18).
- Exits: Scheduled T02, T03, T18; Collecting T07 to T10; Complete T12, T18; Partial T13, T18; Publishing T14, T15; Published T17.
- T3 events: E079, E080, E081, E082, E083, E243 to E248, E253 to E256, E260, E261, E262 all used.
- Missing from the catalogue: period close (E482), publication start (E483), publication failure (E484).

## Changes to T3's register

Published is listed by T3 as terminal for the period; this table lets Published move to Expired, which T3 also lists as terminal. Both stay terminal in the sense that no further work happens on the period. No state added or removed.



## Authority dispositions

D101: durable per-period series records are required for capacity, saturation, quota, forecast inputs and status figures consumed by decisions. Other exporters may use M57 run outcomes. D102 remains OWNER/series-owner policy: no freshness default. Missing freshness prevents G64-1 registration as decision-readable, and historical records cannot become current through an assumed age. Other services' declarations remain their owners' work.

## Input and output closure

Catalogue events named in rows: E003, E079, E080, E081, E082, E083, E240, E243, E244, E245, E246, E247, E248, E253, E254, E255, E256, E260, E261, E262, E482, E483, E484. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| series | String | 0..1 |  |
| period | String | 0..1 |  |
| source_run | String | 0..1 |  |
| producer | String | 0..1 |  |
| sample_set_revision | Integer | 0..1 | min: 0 |
| coverage | JsonObject | 0..1 |  |
| publication_attempt | String | 0..1 |  |
| target | String | 0..1 |  |
| publication_receipt | String | 0..1 |  |
| freshness_policy_revision | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M64_T01

Event: E243 `schedule.declared`. Actor: Service or program owner. Guard: G64-1; exact evidence and authority are in Guards and Authority dispositions. Effects: Register the series, its source, period and freshness limit. Emitted: none.

Pre: RevisionMatches

### M64_T02

Event: E246 `schedule.started`. Actor: Scheduled worker. Guard: G64-2; exact evidence and authority are in Guards and Authority dispositions. Effects: Open the period's sample set under the run id. Emitted: none.

Pre: RevisionMatches

### M64_T03

Event: E079 `capacity.discovery_started`. Actor: Capacity controller. Guard: G64-2; exact evidence and authority are in Guards and Authority dispositions. Effects: Same, for a capacity campaign. Emitted: none.

Pre: RevisionMatches

### M64_T04

Event: E260 `measurement.collected`, E080 `capacity.sampled`, E254 `probe.finished`, E256 `cache.publication_finished`. Actor: Exporter, host metrics producer, probe worker, cache publisher. Guard: G64-3, G64-4; exact evidence and authority are in Guards and Authority dispositions. Effects: Append the samples. Emitted: none.

Pre: RevisionMatches

### M64_T05

Event: same four. Actor: same. Guard: G64-3 or G64-4 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse the samples; count the refusal in coverage. Emitted: E003.

Pre: RevisionMatches

### M64_T06

Event: same four. Actor: same. Guard: G64-4 unknown (no usable timestamp); exact evidence and authority are in Guards and Authority dispositions. Effects: Do not append; record a coverage gap. Emitted: none.

Pre: RevisionMatches

### M64_T07

Event: E482 `measurement.period_closed`, or E083 `capacity.discovery_ended`. Actor: Measurement producer, capacity controller. Guard: G64-5 true; exact evidence and authority are in Guards and Authority dispositions. Effects: Seal the sample set. Emitted: none.

Pre: RevisionMatches

### M64_T08

Event: E482 or E083. Actor: same. Guard: G64-5 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Seal the sample set with its named gaps. Emitted: none.

Pre: RevisionMatches

### M64_T09

Event: E247 `schedule.finished`, result failed. Actor: Scheduled worker. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep any samples as evidence, not as a result. Emitted: none.

Pre: RevisionMatches

### M64_T10

Event: E247, result success, no E482 seen. Actor: Scheduled worker. Guard: G64-5 evaluated now; exact evidence and authority are in Guards and Authority dispositions. Effects: Seal as T07 or T08. Emitted: none.

Pre: RevisionMatches

### M64_T11

Event: E248 `schedule.overdue`. Actor: Scheduler. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: No move. M14 opens the intervention for the series owner. Emitted: none.

Pre: RevisionMatches

### M64_T12

Event: E483 `measurement.publication_started`. Actor: Publisher. Guard: G64-6; exact evidence and authority are in Guards and Authority dispositions. Effects: Reserve the publication attempt. Emitted: none.

Pre: RevisionMatches

### M64_T13

Event: E483. Actor: Publisher. Guard: G64-6, G64-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Reserve the attempt; the output carries the coverage label. Emitted: none.

Pre: RevisionMatches

### M64_T14

Event: E261 `measurement.published`. Actor: Publisher. Guard: G64-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the publication evidence. Emitted: E240.

Pre: RevisionMatches

### M64_T15

Event: E484 `measurement.publication_failed`, certain. Actor: Publisher. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the cause; the sealed samples stay available for a new attempt identity. Emitted: none.

Pre: RevisionMatches

### M64_T16

Event: E484, uncertain. Actor: Publisher. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Read the target back. Then T14 or T15. No second write before the readback. Emitted: none.

Pre: RevisionMatches

### M64_T17

Event: E262 `measurement.expired`. Actor: Measurement clock. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Mark the period no longer current; the data stays readable as history. Emitted: none.

Pre: RevisionMatches

### M64_T18

Event: E262. Actor: Measurement clock. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Record that the period was never published. Emitted: none.

Pre: RevisionMatches

### M64_T19

Event: E262. Actor: Measurement clock. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: No move; the run still owns the period. The reading shows as stale to consumers (M65). Emitted: none.

Pre: RevisionMatches

### M64_T20

Event: E081 `capacity.changed`, E082 `capacity.overload_detected`, E253 `probe.started`, E255 `cache.publication_requested`, E244, E245. Actor: their producers. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emitted: none.

Pre: RevisionMatches

### M64_T21

Event: E246 with the same run id after a collector restart. Actor: Scheduled worker. Guard: G64-2; exact evidence and authority are in Guards and Authority dispositions. Effects: Resume the same sample set. Emitted: none.

Pre: RevisionMatches

### M64_T22

Event: E246 or E245 from a second run for the same period while one is live. Actor: Scheduled worker. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; M57's claim is exclusive. Emitted: none.

Pre: RevisionMatches

### M64_T23

Event: any sample or publication event. Actor: any. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period. Emitted: none.

Pre: RevisionMatches

### M64_T24

Event: any event already processed. Actor: any. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: none.

Pre: RevisionMatches

### M64_T25

Event: E247 cancelled. Actor: Scheduled worker. Guard: exact run claim; explicit cancellation; exact evidence and authority are in Guards and Authority dispositions. Effects: Preserve samples as evidence; record cancelled cause; new attempt needs new run identity. Emitted: none.

Pre: RevisionMatches

### M64_T26

Event: E247 interrupted. Actor: Scheduled worker recovery. Guard: publication outcome unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Read target by publication identity before any rewrite; never infer absent from timeout. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Scheduled | Initial. Meaning and obligations defined by Transition decisions. |
| Collecting | Meaning and obligations defined by Transition decisions. |
| Complete | Meaning and obligations defined by Transition decisions. |
| Partial | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Publishing | Meaning and obligations defined by Transition decisions. |
| Published | Meaning and obligations defined by Transition decisions. |
| Expired | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Scheduled | Scheduled | M64_T01 | RevisionMatches | |
| Scheduled | Collecting | M64_T02 | RevisionMatches | |
| Scheduled | Collecting | M64_T03 | RevisionMatches | |
| Collecting | Collecting | M64_T04 | RevisionMatches | |
| Collecting | Collecting | M64_T05 | RevisionMatches | |
| Collecting | Collecting | M64_T06 | RevisionMatches | |
| Collecting | Complete | M64_T07 | RevisionMatches | |
| Collecting | Partial | M64_T08 | RevisionMatches | |
| Collecting | Failed | M64_T09 | RevisionMatches | |
| Collecting | Complete | M64_T10 | RevisionMatches | |
| Collecting | Partial | M64_T10 | RevisionMatches | |
| Scheduled | Scheduled | M64_T11 | RevisionMatches | |
| Collecting | Collecting | M64_T11 | RevisionMatches | |
| Complete | Publishing | M64_T12 | RevisionMatches | |
| Partial | Publishing | M64_T13 | RevisionMatches | |
| Publishing | Published | M64_T14 | RevisionMatches | |
| Publishing | Failed | M64_T15 | RevisionMatches | |
| Publishing | Publishing | M64_T16 | RevisionMatches | |
| Published | Expired | M64_T17 | RevisionMatches | |
| Scheduled | Expired | M64_T18 | RevisionMatches | |
| Complete | Expired | M64_T18 | RevisionMatches | |
| Partial | Expired | M64_T18 | RevisionMatches | |
| Collecting | Collecting | M64_T19 | RevisionMatches | |
| Publishing | Publishing | M64_T19 | RevisionMatches | |
| Scheduled | Scheduled | M64_T20 | RevisionMatches | |
| Collecting | Collecting | M64_T20 | RevisionMatches | |
| Complete | Complete | M64_T20 | RevisionMatches | |
| Partial | Partial | M64_T20 | RevisionMatches | |
| Publishing | Publishing | M64_T20 | RevisionMatches | |
| Published | Published | M64_T20 | RevisionMatches | |
| Collecting | Collecting | M64_T21 | RevisionMatches | |
| Scheduled | Scheduled | M64_T22 | RevisionMatches | |
| Collecting | Collecting | M64_T22 | RevisionMatches | |
| Complete | Complete | M64_T22 | RevisionMatches | |
| Partial | Partial | M64_T22 | RevisionMatches | |
| Failed | Failed | M64_T22 | RevisionMatches | |
| Publishing | Publishing | M64_T22 | RevisionMatches | |
| Published | Published | M64_T22 | RevisionMatches | |
| Expired | Expired | M64_T22 | RevisionMatches | |
| Failed | Failed | M64_T23 | RevisionMatches | |
| Expired | Expired | M64_T23 | RevisionMatches | |
| Scheduled | Scheduled | M64_T24 | RevisionMatches | |
| Collecting | Collecting | M64_T24 | RevisionMatches | |
| Complete | Complete | M64_T24 | RevisionMatches | |
| Partial | Partial | M64_T24 | RevisionMatches | |
| Failed | Failed | M64_T24 | RevisionMatches | |
| Publishing | Publishing | M64_T24 | RevisionMatches | |
| Published | Published | M64_T24 | RevisionMatches | |
| Expired | Expired | M64_T24 | RevisionMatches | |
| Scheduled | Failed | M64_T25 | RevisionMatches | |
| Collecting | Failed | M64_T25 | RevisionMatches | |
| Complete | Failed | M64_T25 | RevisionMatches | |
| Partial | Failed | M64_T25 | RevisionMatches | |
| Publishing | Publishing | M64_T26 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 26 decision rows, 8 states and 54 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
