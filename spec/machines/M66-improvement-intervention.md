---
id: M66
title: "Improvement intervention"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E240
    type: raises
  - target: ix://agent-ix/ix-board/E274
    type: raises
---
# M66. Improvement intervention

New SPEC for SWM-1621. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- Owner: Board factory analysis. Normative business definition: this repository artifact.
- Subject: one deliberate change to how the factory runs, whose effect is to be measured. Identity: `intervention_id` issued by Board analysis. This is not the operational intervention of M14.
- Spec home: `ix-board/spec/machines/improvement/`.
- Initial state: Proposed.
- Terminal states: Helped, DidNotHelp, Inconclusive, Withdrawn.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Proposed: E267 improvement.proposed
    Proposed --> Applied: E268 improvement.applied
    Proposed --> Withdrawn: E270 withdrawn
    Applied --> Measuring: E269 first measurement
    Measuring --> Measuring: E269
    Measuring --> Helped: E270 helped
    Measuring --> DidNotHelp: E270 did not help
    Measuring --> Inconclusive: E270 inconclusive
    Applied --> Inconclusive: E270 inconclusive, window closed
    Applied --> Withdrawn: E270 withdrawn
    Measuring --> Withdrawn: E270 withdrawn
    Helped --> [*]
    DidNotHelp --> [*]
    Inconclusive --> [*]
    Withdrawn --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M66-T01 | (none) | E267 `improvement.proposed` | Coordinator or assessment owner | G66-1, G66-2 | Proposed | Record hypothesis, measure, scope and expected change | E240 |
| M66-T02 | (none) | E267 | same | G66-1 or G66-2 false | (none) | Refuse | none |
| M66-T03 | Proposed | E268 `improvement.applied` | Authorized owner of the changed rule or arrangement | G66-3, G66-4 | Applied | Record the application time, the baseline (measure, window, sample count) and the measurement window | E240 |
| M66-T04 | Proposed | E268 | same | G66-3 false (no baseline) | Proposed | Refuse (kb `ApplyNeedsBaseline`) | none |
| M66-T05 | Proposed | E268 | same | G66-4 false or unknown | Proposed | Refuse; name the missing authority | none |
| M66-T06 | Proposed | E270 `improvement.ended`, withdrawn | Assessment owner | G66-8 | Withdrawn | Record the reason | E240 |
| M66-T07 | Applied | E269 `improvement.measured` | Board analysis | G66-5 | Measuring | Store the before-and-after evidence and its coverage | none |
| M66-T08 | Measuring | E269 | Board analysis | G66-5 | Measuring | Add the evidence | none |
| M66-T09 | Applied, Measuring | E269 | Board analysis | G66-5 false (different population or measure) | same | Refuse the measurement | E003 |
| M66-T10 | Measuring | E270, helped | Assessment owner | G66-6, G66-7, and the measure moved as expected | Helped | Record the judgement and its figures | E240 |
| M66-T11 | Measuring | E270, did not help | Assessment owner | G66-6, G66-7 | DidNotHelp | Same | E240 |
| M66-T12 | Measuring | E270, inconclusive | Assessment owner | G66-6, G66-7 false | Inconclusive | Record the coverage that was reached | E240 |
| M66-T13 | Applied | E270, inconclusive | Assessment owner | G66-6 (window closed, no measurement) | Inconclusive | Same | E240 |
| M66-T14 | Measuring | E270, helped or did not help | Assessment owner | G66-7 false or unknown | Measuring | Refuse: a verdict needs the minimum coverage. Inconclusive is the legal exit | none |
| M66-T15 | Applied, Measuring | E270, any verdict | Assessment owner | G66-6 false (window still open) | same | Refuse, except withdrawn | none |
| M66-T16 | Applied, Measuring | E270, withdrawn | Assessment owner | G66-8 | Withdrawn | Record the reason (change reverted, superseded, baseline invalid) | E240 |
| M66-T17 | Applied, Measuring | E488 `improvement.window_elapsed` | Board analysis clock | none | same | No move. Opens the duty to judge on the assessment owner (M68 instance; M14 if it goes overdue) | E274 |
| M66-T18 | Proposed | E488 or E269 | any | none | Proposed | Refuse; nothing is applied | none |
| M66-T19 | any | any event already processed | any | duplicate | same | None | none |
| M66-T20 | Helped, DidNotHelp, Inconclusive, Withdrawn | E268, E269, E270, E488 | any | none | same | Refuse the move; keep E269 as late evidence | none |
| M66-T21 | Proposed | E268 twice from two actors at once | Authorized owner | record revision does not match | Proposed or Applied | The first commit wins; the second is refused as stale | none |

| M66-T22 | Measuring | E270 helped or did_not_help | Assessment owner | comparison of actual figures with the declared direction and size absent or unknown | Measuring | Refuse verdict; require comparable evidence or choose Inconclusive after window close | none |
| M66-T23 | Proposed, Applied, Measuring | E228 interrupted | Assessment recovery | worker interrupted | same | Recover immutable baseline, policy revision and accepted samples; retain judgement duty | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G66-1 hypothesis recorded | The proposal states the measure, the expected direction and size, and the scope | Proposal payload | Refuse |
| G66-2 proposer authorized | The proposer is the program's coordinator or an assessment owner (M67) | Program record M03 | Refuse |
| G66-3 baseline recorded | The measure, baseline window and sample count before the change are stored | M64 published periods | Refuse |
| G66-4 applier authorized | The actor owns the rule or arrangement being changed, or holds the owner's decision (M23) | Owner record; decision receipt | Refuse |
| G66-5 comparable population | The measurement uses the declared measure and a population comparable to the baseline | Board analysis, journal interval | Refuse |
| G66-6 window closed | The declared measurement window has ended | E488 seen | Refuse |
| G66-7 minimum coverage | The after-sample count meets the declared minimum | M64 coverage | Treated as false |
| G66-8 withdrawal reason | A reason is given and the actor is the assessment owner or the applier | Payload | Refuse |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Measurement window | Board analysis | E488. No state change |

## Behavioral invariants

1. Applied implies a recorded baseline.
2. Helped and DidNotHelp require the minimum coverage; too few samples can only end Inconclusive or Withdrawn.
3. No intervention stays Applied or Measuring without an owner of the duty to judge it after its window closes.
4. A rule changes only on a proposal that carries its figures (kb `Coordinator obligations`); the decision to keep or revert the change is the owner's (M23), not this machine's.

## Existing code

| Existing | Disposition |
|---|---|
| kb `Intervention lifecycle`: Applied, Helped, DidNotHelp; record created at Applied by `flow round --intervene`; `judge_helped`, `judge_did_not_help` | Kept: T03, T10, T11. `flow round --intervene` may issue E267 and E268 in one command |
| `flow round` writing `factory.intervention_outcome` | Kept as the producer of E270; old kind stays in the decoder |
| Audit 01 finding: no withdraw exit, too few samples keeps it Applied forever | Changed: Inconclusive (T12, T13) and Withdrawn (T06, T16) |
| Audit 01 finding: the coordinator skill never passes `--intervene`, so no record is ever produced | Changed: the weekly improvement round (M68 duty) must end with either E267 for each change made or a recorded "no change"; see M68 |
| Board stalls and logjam views (audit 02 row 29) | Kept as inputs to a proposal. Operational pushes are M14, separate (T3 9.3) |

## Checks

- Reachable: Proposed (T01); Applied (T03); Measuring (T07); Helped (T10); DidNotHelp (T11); Inconclusive (T12, T13); Withdrawn (T06, T16).
- Exits: Proposed T03, T06; Applied T07, T13, T16; Measuring T10, T11, T12, T16.
- T3 events E267 to E270 all used.
- Missing from the catalogue: the window clock (E488).

## Changes to T3's register

None.



## Authority dispositions

D105 remains OWNER/measure-owner policy: no minimum coverage or measurement-window default. Application T03 requires approved measure policy, baseline and positive bounded window. Helped/DidNotHelp remain blocked until that policy and actual sample evidence satisfy G66-7. D106 requires an E267 proposal for factory process changes, with reviewer confirmation against the changed M02 revision. A judgement records evidence; authority to keep/revert remains M23.

## Input and output closure

Catalogue events named in rows: E003, E228, E240, E267, E268, E269, E270, E274, E488. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| intervention | String | 0..1 |  |
| hypothesis | String | 0..1 |  |
| measure | String | 0..1 |  |
| scope | String | 0..1 |  |
| baseline_periods | String | 0..1 |  |
| measurement_policy_revision | String | 0..1 |  |
| window_end | Timestamp | 0..1 |  |
| minimum_samples | Integer | 0..1 | min: 0 |
| after_coverage | JsonObject | 0..1 |  |
| judgement_owner | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M66_T01

Event: E267 `improvement.proposed`. Actor: Coordinator or assessment owner. Guard: G66-1, G66-2; exact evidence and authority are in Guards and Authority dispositions. Effects: Record hypothesis, measure, scope and expected change. Emitted: E240.

Pre: RevisionMatches

### M66_T02

Event: E267. Actor: same. Guard: G66-1 or G66-2 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse. Emitted: none.

Pre: RevisionMatches

### M66_T03

Event: E268 `improvement.applied`. Actor: Authorized owner of the changed rule or arrangement. Guard: G66-3, G66-4; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the application time, the baseline (measure, window, sample count) and the measurement window. Emitted: E240.

Pre: RevisionMatches

### M66_T04

Event: E268. Actor: same. Guard: G66-3 false (no baseline); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse (kb `ApplyNeedsBaseline`). Emitted: none.

Pre: RevisionMatches

### M66_T05

Event: E268. Actor: same. Guard: G66-4 false or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; name the missing authority. Emitted: none.

Pre: RevisionMatches

### M66_T06

Event: E270 `improvement.ended`, withdrawn. Actor: Assessment owner. Guard: G66-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the reason. Emitted: E240.

Pre: RevisionMatches

### M66_T07

Event: E269 `improvement.measured`. Actor: Board analysis. Guard: G66-5; exact evidence and authority are in Guards and Authority dispositions. Effects: Store the before-and-after evidence and its coverage. Emitted: none.

Pre: RevisionMatches

### M66_T08

Event: E269. Actor: Board analysis. Guard: G66-5; exact evidence and authority are in Guards and Authority dispositions. Effects: Add the evidence. Emitted: none.

Pre: RevisionMatches

### M66_T09

Event: E269. Actor: Board analysis. Guard: G66-5 false (different population or measure); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse the measurement. Emitted: E003.

Pre: RevisionMatches

### M66_T10

Event: E270, helped. Actor: Assessment owner. Guard: G66-6, G66-7, and the measure moved as expected; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the judgement and its figures. Emitted: E240.

Pre: RevisionMatches

### M66_T11

Event: E270, did not help. Actor: Assessment owner. Guard: G66-6, G66-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Same. Emitted: E240.

Pre: RevisionMatches

### M66_T12

Event: E270, inconclusive. Actor: Assessment owner. Guard: G66-6, G66-7 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the coverage that was reached. Emitted: E240.

Pre: RevisionMatches

### M66_T13

Event: E270, inconclusive. Actor: Assessment owner. Guard: G66-6 (window closed, no measurement); exact evidence and authority are in Guards and Authority dispositions. Effects: Same. Emitted: E240.

Pre: RevisionMatches

### M66_T14

Event: E270, helped or did not help. Actor: Assessment owner. Guard: G66-7 false or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse: a verdict needs the minimum coverage. Inconclusive is the legal exit. Emitted: none.

Pre: RevisionMatches

### M66_T15

Event: E270, any verdict. Actor: Assessment owner. Guard: G66-6 false (window still open); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse, except withdrawn. Emitted: none.

Pre: RevisionMatches

### M66_T16

Event: E270, withdrawn. Actor: Assessment owner. Guard: G66-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the reason (change reverted, superseded, baseline invalid). Emitted: E240.

Pre: RevisionMatches

### M66_T17

Event: E488 `improvement.window_elapsed`. Actor: Board analysis clock. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: No move. Opens the duty to judge on the assessment owner (M68 instance; M14 if it goes overdue). Emitted: E274.

Pre: RevisionMatches

### M66_T18

Event: E488 or E269. Actor: any. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; nothing is applied. Emitted: none.

Pre: RevisionMatches

### M66_T19

Event: any event already processed. Actor: any. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: none.

Pre: RevisionMatches

### M66_T20

Event: E268, E269, E270, E488. Actor: any. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse the move; keep E269 as late evidence. Emitted: none.

Pre: RevisionMatches

### M66_T21

Event: E268 twice from two actors at once. Actor: Authorized owner. Guard: record revision does not match; exact evidence and authority are in Guards and Authority dispositions. Effects: The first commit wins; the second is refused as stale. Emitted: none.

Pre: RevisionMatches

### M66_T22

Event: E270 helped or did_not_help. Actor: Assessment owner. Guard: expected direction and size not established or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse verdict; require comparable evidence or choose Inconclusive after window close. Emitted: none.

Pre: RevisionMatches

### M66_T23

Event: E228 interrupted. Actor: Assessment recovery. Guard: worker interrupted; exact evidence and authority are in Guards and Authority dispositions. Effects: Recover immutable baseline, policy revision and accepted samples; retain judgement duty. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Proposed | Initial. Meaning and obligations defined by Transition decisions. |
| Applied | Meaning and obligations defined by Transition decisions. |
| Withdrawn | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Measuring | Meaning and obligations defined by Transition decisions. |
| Helped | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| DidNotHelp | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Inconclusive | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Proposed | M66_T01 | RevisionMatches | |
| Proposed | Applied | M66_T03 | RevisionMatches | |
| Proposed | Proposed | M66_T04 | RevisionMatches | |
| Proposed | Proposed | M66_T05 | RevisionMatches | |
| Proposed | Withdrawn | M66_T06 | RevisionMatches | |
| Applied | Measuring | M66_T07 | RevisionMatches | |
| Measuring | Measuring | M66_T08 | RevisionMatches | |
| Applied | Applied | M66_T09 | RevisionMatches | |
| Measuring | Measuring | M66_T09 | RevisionMatches | |
| Measuring | Helped | M66_T10 | RevisionMatches | |
| Measuring | DidNotHelp | M66_T11 | RevisionMatches | |
| Measuring | Inconclusive | M66_T12 | RevisionMatches | |
| Applied | Inconclusive | M66_T13 | RevisionMatches | |
| Measuring | Measuring | M66_T14 | RevisionMatches | |
| Applied | Applied | M66_T15 | RevisionMatches | |
| Measuring | Measuring | M66_T15 | RevisionMatches | |
| Applied | Withdrawn | M66_T16 | RevisionMatches | |
| Measuring | Withdrawn | M66_T16 | RevisionMatches | |
| Applied | Applied | M66_T17 | RevisionMatches | |
| Measuring | Measuring | M66_T17 | RevisionMatches | |
| Proposed | Proposed | M66_T18 | RevisionMatches | |
| Proposed | Proposed | M66_T19 | RevisionMatches | |
| Applied | Applied | M66_T19 | RevisionMatches | |
| Withdrawn | Withdrawn | M66_T19 | RevisionMatches | |
| Measuring | Measuring | M66_T19 | RevisionMatches | |
| Helped | Helped | M66_T19 | RevisionMatches | |
| DidNotHelp | DidNotHelp | M66_T19 | RevisionMatches | |
| Inconclusive | Inconclusive | M66_T19 | RevisionMatches | |
| Withdrawn | Withdrawn | M66_T20 | RevisionMatches | |
| Helped | Helped | M66_T20 | RevisionMatches | |
| DidNotHelp | DidNotHelp | M66_T20 | RevisionMatches | |
| Inconclusive | Inconclusive | M66_T20 | RevisionMatches | |
| Proposed | Proposed | M66_T21 | RevisionMatches | |
| Proposed | Applied | M66_T21 | RevisionMatches | |
| Measuring | Measuring | M66_T22 | RevisionMatches | |
| Proposed | Proposed | M66_T23 | RevisionMatches | |
| Applied | Applied | M66_T23 | RevisionMatches | |
| Measuring | Measuring | M66_T23 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 23 decision rows, 7 states and 38 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
