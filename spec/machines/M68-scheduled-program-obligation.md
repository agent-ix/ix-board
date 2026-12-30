---
id: M68
title: "Scheduled program obligation"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E274
    type: raises
  - target: ix://agent-ix/ix-board/E494
    type: raises
  - target: ix://agent-ix/ix-board/E495
    type: raises
---
# M68. Scheduled program obligation

New SPEC for SWM-1623. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- Owner: Board schedule controller.
- Subject: one instance of one declared recurring duty (a review, report, audit or other recurring responsibility) for one program, role and period. Identity: duty id from the declaration, plus program, plus period or deadline.
- Spec home: `ix-board/spec/machines/scheduled-obligation/`. The list of duties and their times is a declared table the controller reads; it is the Board duty table below.
- Initial state: Scheduled.
- Terminal states: Closed, Waived.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Scheduled: E243 schedule.declared
    Scheduled --> Due: E244 schedule.due
    Due --> Assigned: E274 obligation.assigned
    Assigned --> InProgress: E246 or E271 started
    InProgress --> Waiting: E493 wait entered
    Waiting --> InProgress: E493 wait left
    InProgress --> Submitted: E247 or E272 submitted
    Submitted --> Accepted: E275 obligation.accepted
    Submitted --> InProgress: E492 returned
    Accepted --> Closed: E494 obligation.closed
    Due --> Overdue: E248
    Assigned --> Overdue: E248
    InProgress --> Overdue: E248
    Waiting --> Overdue: E248
    Overdue --> Submitted: E247 or E272, late
    Overdue --> Closed: E495 lapsed
    Overdue --> Waived: E276
    Scheduled --> Waived: E276
    Due --> Waived: E276
    Assigned --> Waived: E276
    InProgress --> Waived: E276
    Waiting --> Waived: E276
    Closed --> [*]
    Waived --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M68-T01 | (none) | E243 `schedule.declared` | Service or program owner | G68-1 | Scheduled | Create the next instance of the duty | none |
| M68-T02 | (none) | E243 | same | G68-1 false | (none) | Refuse the declaration (unknown role, both an interval and clock times, no artifact named) | none |
| M68-T03 | Scheduled | E244 `schedule.due` | Scheduler | G68-2 | Due | Mark the instance due with its deadline | none |
| M68-T04 | Due | E274 `obligation.assigned` | Board schedule controller | G68-3 | Assigned | Bind the instance to the session that holds the role; show it in that role's obligations (M11, M07) | E274 |
| M68-T05 | Due | E274 | Board schedule controller | G68-3 false or unknown (no live holder of the role) | Due | No move; record that the role is unstaffed. The clock continues | none |
| M68-T06 | Assigned | E246 `schedule.started`, or E271 `assessment.opened` for an assessment duty | Duty owner | G68-4 | InProgress | Record the start | none |
| M68-T07 | InProgress | E493 `obligation.wait_changed`, entered | Duty owner through Runtime | G68-5 | Waiting | Record the wait id | none |
| M68-T08 | Waiting | E493, left | Runtime | G68-5 | InProgress | Clear the wait | none |
| M68-T09 | InProgress | E493, entered | Duty owner | G68-5 false (no registered wait behind it) | InProgress | Refuse | none |
| M68-T10 | InProgress | E247 `schedule.finished` success, or E272 `assessment.submitted` | Duty owner | G68-6, G68-7 | Submitted | Store the artifact reference and the time done | none |
| M68-T11 | Assigned | E247 success or E272 | Duty owner | G68-6, G68-7 | Submitted | Same (the start was not recorded separately; the submission stands for both) | none |
| M68-T12 | InProgress, Assigned | E247 success or E272 | Duty owner | G68-6 false (the duty id is not declared, or the artifact is missing) | same | Refuse | none |
| M68-T13 | InProgress, Assigned | E247 success or E272 | Duty owner | G68-7 false (outside the window of a clock-time duty) | same | Refuse for this deadline; the record may match another instance | none |
| M68-T14 | InProgress | E247, failed | Duty owner | none | Assigned | Record the failed attempt; the duty is still owed | none |
| M68-T15 | Submitted | E275 `obligation.accepted` | Authorized receiver (see section "Who accepts") | G68-8 | Accepted | Record acceptance and its evidence | none |
| M68-T16 | Submitted | E492 `obligation.returned` | Authorized receiver | G68-9 | InProgress | Record the reason; the duty is owed again under the same instance | none |
| M68-T17 | Submitted | E275 | Authorized receiver | G68-8 false or unknown | Submitted | Refuse; name the missing evidence | none |
| M68-T18 | Accepted | E494 `obligation.closed` | Board schedule controller | G68-10 | Closed | Close the instance as done or done late; create the next instance (T01) | E494 |
| M68-T19 | Due, Assigned, InProgress, Waiting | E248 `schedule.overdue` | Scheduler | none | Overdue | Mark overdue. M14 opens one intervention for the duty owner | none |
| M68-T20 | Overdue | E247 success or E272 | Duty owner | G68-6 | Submitted | Store the artifact, marked late | none |
| M68-T21 | Overdue | E274 | Board schedule controller | G68-3 | Overdue | Bind the role holder; stays Overdue | E274 |
| M68-T22 | Overdue | E495 `obligation.lapsed` | Board schedule controller | G68-11 | Closed | Close with outcome `lapsed`; the miss stays on record and counts in M64. The newer instance carries the duty | E495, E494 |
| M68-T23 | Scheduled, Due, Assigned, InProgress, Waiting, Overdue | E276 `obligation.waived` | Authorized owner | G68-12 | Waived | Record reason and authority; withdraw any M14 intervention for it | none |
| M68-T24 | Submitted, Accepted | E276 | Authorized owner | none | same | Refuse: the work is done; accept or return it | none |
| M68-T25 | Submitted, Accepted | E248 | Scheduler | none | same | No move: nothing more is owed by the duty owner | none |
| M68-T26 | any | E273 `assessment.completed` for an assessment duty | Assessment owner | none | per T15 | Treated as the acceptance evidence for T15 | none |
| M68-T27 | any | any event already processed | any | duplicate | same | None | none |
| M68-T28 | Closed, Waived | any | any | none | same | Refuse; keep as late evidence | none |
| M68-T29 | Assigned, InProgress, Waiting | the bound session ended or was replaced (E066, E116, read as evidence) | Board schedule controller | none | Due | Unbind; the duty is assigned again to the successor by T04 | none |
| M68-T30 | Scheduled | E243 changed (interval, time, role) | Program owner | G68-1 | Scheduled | Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms | none |

| M68-T31 | any | E243 stale declaration | Board schedule controller | expected declaration revision differs | same | Refuse; due instances keep their captured terms | none |
| M68-T32 | Scheduled | E243 wake or triage | Board schedule controller | missed policy pending D110 | Scheduled | Refuse instantiation until OWNER policy recorded; no guessed lapse/carry | none |
| M68-T33 | InProgress, Waiting | E247 cancelled | Duty owner | exact role/session binding; cancelled attempt receipt | Assigned | Preserve outstanding duty and resume coverage; cancellation is not a waiver | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G68-1 valid declaration | The duty has an id, a role, exactly one of an interval or clock times with a zone and window, a named artifact or receipt, and a missed-instance policy (`carry` or `lapse`) | The declared duty table | Refuse |
| G68-2 due | The interval since the last closed instance has passed, or the window of the next clock time has opened | Schedule clock, last instance | No move |
| G68-3 role held | A live session holds the role for the program | Runtime role assignment, Relay registration | No move |
| G68-4 owner is the role holder | The actor is the bound session | Runtime | Refuse |
| G68-5 registered wait | A wait with this id is registered and covers this duty (M24) | Runtime resume authority | Refuse |
| G68-6 declared and evidenced | The duty id is declared for this program, and the artifact or receipt the declaration names exists | Declared table; the artifact's own record | Refuse |
| G68-7 inside the window | For a clock-time duty: the action time is no earlier than the window before the deadline. For an interval duty: always true | Action time | Refuse |
| G68-8 acceptance evidence | The evidence named for this duty in "Who accepts" is verified | See that table | Refuse |
| G68-9 return reason | The receiver names what is missing | Payload | Refuse |
| G68-10 accepted | The instance is Accepted | Instance | n/a |
| G68-11 lapse allowed | The duty's policy is `lapse` and a newer instance of the same duty is Due or later | Declared table; instances | Refuse |
| G68-12 waiver authority | The actor is the owner, or holds the owner's decision (M23), and gives a reason | Decision receipt | Refuse |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Interval since the last closed instance | Board schedule controller | E244 |
| Daily clock time less window | Board schedule controller | E244 |
| Deadline (clock time, or interval end) | Board schedule controller | E248 |

## Behavioral invariants

1. A duty reads done only from a recorded, evidenced submission. Activity without a record is not done; a record without its artifact is not done.
2. The duties, intervals and times live in one declared table. No tool or skill holds its own copy.
3. One open instance per duty and period.
4. An overdue duty has exactly one operational intervention (M14) and it is withdrawn when the instance leaves Overdue.
5. A scheduled receipt records cadence only. It does not settle a coordinator pass (M07), which needs its own verified results.

## The coordinator's declared duties

Sourced duty terms adopted as Board declarations, subject to the policy restrictions below. Each row is one duty the controller instantiates per program.

| Duty id | Role | When due | Artifact or receipt required (G68-6) | Who accepts (G68-8) | Missed policy |
|---|---|---|---|---|---|
| `wake` | coordinator | every 30 minutes | A coordinator observation (M08, E059) and a fleet tick run in the interval, and the actions they emitted executed or their refusal recorded | Board schedule controller, on the M07 pass record for the interval being Settled or Waiting with a registered resume | pending OWNER D110 |
| `triage` | coordinator | every 2 hours | The check-in record for the triage with rate, cause and change (or "no change") | Board schedule controller, on the record existing with all three fields | pending OWNER D110 |
| `morning-report` | coordinator | 07:00, zone -08:00, window 30 minutes | The status report page for that due time | Board schedule controller, on reading the page back and its due time matching | carry |
| `evening-report` | coordinator | 17:00, zone -08:00, window 30 minutes | Same | Same | carry |
| `improvement-round` | coordinator | every 7 days | A stored `flow round` record; for each change made, an M66 proposal (E267); each proposed rule change put to the owner with its figures (M23) | Board schedule controller, on the round record and on every proposal having either an M66 id or a decision id | carry |

Who accepts, in general:

| Duty kind | Authorized receiver |
|---|---|
| A duty whose artifact can be verified mechanically (the five above) | Board schedule controller, as the declared receiver |
| An assessment (retro, department health, program review, audit) | The M67 machine: E273 completed is the acceptance |
| A report or review addressed to a person | That person, or the owner |

## Existing code

| Existing | Disposition |
|---|---|
| `ix-board schedule obligations --declared`, `schedule record` and the `obligations/<program>.jsonl` actions file (audit 02 row 37: `Outcome` enum only) | Kept as storage and command surface. `schedule record` becomes the submission (T10, T11, T20). Rewritten around instances with the states above (T3 9.3) |
| `schedule record` refusing an id the note does not declare | Kept: T12 |
| Clock-time rule "done only if recorded no earlier than the window before the deadline" | Kept: G68-7, T13 |
| Recorded cases in `rules/coordinator-obligations/cases/` | Kept as replay inputs for this table |
| Board `cadence` `DueState` NotDue, Due, Overdue (audit 02 row 43) | That is M57. This machine consumes its E244 and E248 |
| Coordinator skill steps that call `schedule record` | Kept; generated from this table |
| dev-team status-report skill duplicating the report duty (audit 01 row 14) | Changed: the duty exists once, here; the skill renders |
| Today: a duty is "done" on the coordinator's own word that it did it | Changed: acceptance needs the artifact (G68-6, G68-8) |

## Checks

- Reachable: Scheduled (T01); Due (T03); Assigned (T04); InProgress (T06); Waiting (T07); Submitted (T10, T11, T20); Accepted (T15); Overdue (T19); Waived (T23); Closed (T18, T22).
- Exits: Scheduled T03, T23; Due T04, T19, T23; Assigned T06, T11, T19, T23; InProgress T07, T10, T19, T23; Waiting T08, T19, T23; Submitted T15, T16; Accepted T18; Overdue T20, T22, T23.
- T3 events: E243, E244, E246, E247, E248, E271, E272, E273, E274, E275, E276 used. E245 `schedule.claimed` moves M57 and is not consumed here.
- Missing from the catalogue: returned (E492), wait changed (E493), closed (E494), lapsed (E495).

## Changes to T3's register

None to states. Closed carries an outcome (`done`, `done late`, `lapsed`) so a missed interval duty can end without a waiver and without being hidden.



## Authority dispositions

D109: wake is a cadence receipt accepted only from an M07 Settled or Waiting record with verified registered resume; manually typed done is refused. D110 remains OWNER policy: wake/triage carry-versus-lapse is explicitly pending, so no declaration or automatic lapse for either is authorized until that policy is supplied. D111: report schedule is fixed -08:00; DST does not alter it. Normative duty terms are in this repository, not the KB.

## Input and output closure

Catalogue events named in rows: E066, E116, E243, E244, E246, E247, E248, E271, E272, E273, E274, E275, E276, E492, E493, E494, E495. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| duty | String | 0..1 |  |
| program | String | 0..1 |  |
| period | String | 0..1 |  |
| declaration_revision | Integer | 0..1 | min: 0 |
| role | String | 0..1 |  |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |
| missed_policy | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| artifact_reference | String | 0..1 |  |
| acceptance_reference | String | 0..1 |  |
| registered_wait | String | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M68_T01

Event: E243 `schedule.declared`. Actor: Service or program owner. Guard: G68-1; exact evidence and authority are in Guards and Authority dispositions. Effects: Create the next instance of the duty. Emitted: none.

Pre: RevisionMatches

### M68_T02

Event: E243. Actor: same. Guard: G68-1 false; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse the declaration (unknown role, both an interval and clock times, no artifact named). Emitted: none.

Pre: RevisionMatches

### M68_T03

Event: E244 `schedule.due`. Actor: Scheduler. Guard: G68-2; exact evidence and authority are in Guards and Authority dispositions. Effects: Mark the instance due with its deadline. Emitted: none.

Pre: RevisionMatches

### M68_T04

Event: E274 `obligation.assigned`. Actor: Board schedule controller. Guard: G68-3; exact evidence and authority are in Guards and Authority dispositions. Effects: Bind the instance to the session that holds the role; show it in that role's obligations (M11, M07). Emitted: E274.

Pre: RevisionMatches

### M68_T05

Event: E274. Actor: Board schedule controller. Guard: G68-3 false or unknown (no live holder of the role); exact evidence and authority are in Guards and Authority dispositions. Effects: No move; record that the role is unstaffed. The clock continues. Emitted: none.

Pre: RevisionMatches

### M68_T06

Event: E246 `schedule.started`, or E271 `assessment.opened` for an assessment duty. Actor: Duty owner. Guard: G68-4; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the start. Emitted: none.

Pre: RevisionMatches

### M68_T07

Event: E493 `obligation.wait_changed`, entered. Actor: Duty owner through Runtime. Guard: G68-5; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the wait id. Emitted: none.

Pre: RevisionMatches

### M68_T08

Event: E493, left. Actor: Runtime. Guard: G68-5; exact evidence and authority are in Guards and Authority dispositions. Effects: Clear the wait. Emitted: none.

Pre: RevisionMatches

### M68_T09

Event: E493, entered. Actor: Duty owner. Guard: G68-5 false (no registered wait behind it); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse. Emitted: none.

Pre: RevisionMatches

### M68_T10

Event: E247 `schedule.finished` success, or E272 `assessment.submitted`. Actor: Duty owner. Guard: G68-6, G68-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Store the artifact reference and the time done. Emitted: none.

Pre: RevisionMatches

### M68_T11

Event: E247 success or E272. Actor: Duty owner. Guard: G68-6, G68-7; exact evidence and authority are in Guards and Authority dispositions. Effects: Same (the start was not recorded separately; the submission stands for both). Emitted: none.

Pre: RevisionMatches

### M68_T12

Event: E247 success or E272. Actor: Duty owner. Guard: G68-6 false (the duty id is not declared, or the artifact is missing); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse. Emitted: none.

Pre: RevisionMatches

### M68_T13

Event: E247 success or E272. Actor: Duty owner. Guard: G68-7 false (outside the window of a clock-time duty); exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse for this deadline; the record may match another instance. Emitted: none.

Pre: RevisionMatches

### M68_T14

Event: E247, failed. Actor: Duty owner. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the failed attempt; the duty is still owed. Emitted: none.

Pre: RevisionMatches

### M68_T15

Event: E275 `obligation.accepted`. Actor: Authorized receiver (see section "Who accepts"). Guard: G68-8; exact evidence and authority are in Guards and Authority dispositions. Effects: Record acceptance and its evidence. Emitted: none.

Pre: RevisionMatches

### M68_T16

Event: E492 `obligation.returned`. Actor: Authorized receiver. Guard: G68-9; exact evidence and authority are in Guards and Authority dispositions. Effects: Record the reason; the duty is owed again under the same instance. Emitted: none.

Pre: RevisionMatches

### M68_T17

Event: E275. Actor: Authorized receiver. Guard: G68-8 false or unknown; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; name the missing evidence. Emitted: none.

Pre: RevisionMatches

### M68_T18

Event: E494 `obligation.closed`. Actor: Board schedule controller. Guard: G68-10; exact evidence and authority are in Guards and Authority dispositions. Effects: Close the instance as done or done late; create the next instance (T01). Emitted: E494.

Pre: RevisionMatches

### M68_T19

Event: E248 `schedule.overdue`. Actor: Scheduler. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Mark overdue. M14 opens one intervention for the duty owner. Emitted: none.

Pre: RevisionMatches

### M68_T20

Event: E247 success or E272. Actor: Duty owner. Guard: G68-6; exact evidence and authority are in Guards and Authority dispositions. Effects: Store the artifact, marked late. Emitted: none.

Pre: RevisionMatches

### M68_T21

Event: E274. Actor: Board schedule controller. Guard: G68-3; exact evidence and authority are in Guards and Authority dispositions. Effects: Bind the role holder; stays Overdue. Emitted: E274.

Pre: RevisionMatches

### M68_T22

Event: E495 `obligation.lapsed`. Actor: Board schedule controller. Guard: G68-11; exact evidence and authority are in Guards and Authority dispositions. Effects: Close with outcome `lapsed`; the miss stays on record and counts in M64. The newer instance carries the duty. Emitted: E495, E494.

Pre: RevisionMatches

### M68_T23

Event: E276 `obligation.waived`. Actor: Authorized owner. Guard: G68-12; exact evidence and authority are in Guards and Authority dispositions. Effects: Record reason and authority; withdraw any M14 intervention for it. Emitted: none.

Pre: RevisionMatches

### M68_T24

Event: E276. Actor: Authorized owner. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse: the work is done; accept or return it. Emitted: none.

Pre: RevisionMatches

### M68_T25

Event: E248. Actor: Scheduler. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: No move: nothing more is owed by the duty owner. Emitted: none.

Pre: RevisionMatches

### M68_T26

Event: E273 `assessment.completed` for an assessment duty. Actor: Assessment owner. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Treated as the acceptance evidence for T15. Emitted: none.

Pre: RevisionMatches

### M68_T27

Event: any event already processed. Actor: any. Guard: duplicate; exact evidence and authority are in Guards and Authority dispositions. Effects: None. Emitted: none.

Pre: RevisionMatches

### M68_T28

Event: any. Actor: any. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; keep as late evidence. Emitted: none.

Pre: RevisionMatches

### M68_T29

Event: the bound session ended or was replaced (E066, E116, read as evidence). Actor: Board schedule controller. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Unbind; the duty is assigned again to the successor by T04. Emitted: none.

Pre: RevisionMatches

### M68_T30

Event: E243 changed (interval, time, role). Actor: Program owner. Guard: G68-1; exact evidence and authority are in Guards and Authority dispositions. Effects: Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms. Emitted: none.

Pre: RevisionMatches

### M68_T31

Event: E243 stale declaration. Actor: Board schedule controller. Guard: expected declaration revision differs; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse; due instances keep their captured terms. Emitted: none.

Pre: RevisionMatches

### M68_T32

Event: E243 wake or triage. Actor: Board schedule controller. Guard: missed policy pending D110; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse instantiation until OWNER policy recorded; no guessed lapse/carry. Emitted: none.

Pre: RevisionMatches

### M68_T33

Event: E247 cancelled. Actor: Duty owner. Guard: exact role/session binding; cancelled attempt receipt; exact evidence and authority are in Guards and Authority dispositions. Effects: Preserve outstanding duty and resume coverage; cancellation is not a waiver. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Scheduled | Initial. Meaning and obligations defined by Transition decisions. |
| Due | Meaning and obligations defined by Transition decisions. |
| Assigned | Meaning and obligations defined by Transition decisions. |
| InProgress | Meaning and obligations defined by Transition decisions. |
| Waiting | Meaning and obligations defined by Transition decisions. |
| Submitted | Meaning and obligations defined by Transition decisions. |
| Accepted | Meaning and obligations defined by Transition decisions. |
| Closed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Overdue | Meaning and obligations defined by Transition decisions. |
| Waived | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Scheduled | Scheduled | M68_T01 | RevisionMatches | |
| Scheduled | Due | M68_T03 | RevisionMatches | |
| Due | Assigned | M68_T04 | RevisionMatches | |
| Due | Due | M68_T05 | RevisionMatches | |
| Assigned | InProgress | M68_T06 | RevisionMatches | |
| InProgress | Waiting | M68_T07 | RevisionMatches | |
| Waiting | InProgress | M68_T08 | RevisionMatches | |
| InProgress | InProgress | M68_T09 | RevisionMatches | |
| InProgress | Submitted | M68_T10 | RevisionMatches | |
| Assigned | Submitted | M68_T11 | RevisionMatches | |
| Assigned | Assigned | M68_T12 | RevisionMatches | |
| InProgress | InProgress | M68_T12 | RevisionMatches | |
| Assigned | Assigned | M68_T13 | RevisionMatches | |
| InProgress | InProgress | M68_T13 | RevisionMatches | |
| InProgress | Assigned | M68_T14 | RevisionMatches | |
| Submitted | Accepted | M68_T15 | RevisionMatches | |
| Submitted | InProgress | M68_T16 | RevisionMatches | |
| Submitted | Submitted | M68_T17 | RevisionMatches | |
| Accepted | Closed | M68_T18 | RevisionMatches | |
| Due | Overdue | M68_T19 | RevisionMatches | |
| Assigned | Overdue | M68_T19 | RevisionMatches | |
| InProgress | Overdue | M68_T19 | RevisionMatches | |
| Waiting | Overdue | M68_T19 | RevisionMatches | |
| Overdue | Submitted | M68_T20 | RevisionMatches | |
| Overdue | Overdue | M68_T21 | RevisionMatches | |
| Overdue | Closed | M68_T22 | RevisionMatches | |
| Scheduled | Waived | M68_T23 | RevisionMatches | |
| Due | Waived | M68_T23 | RevisionMatches | |
| Assigned | Waived | M68_T23 | RevisionMatches | |
| InProgress | Waived | M68_T23 | RevisionMatches | |
| Waiting | Waived | M68_T23 | RevisionMatches | |
| Overdue | Waived | M68_T23 | RevisionMatches | |
| Submitted | Submitted | M68_T24 | RevisionMatches | |
| Accepted | Accepted | M68_T24 | RevisionMatches | |
| Submitted | Submitted | M68_T25 | RevisionMatches | |
| Accepted | Accepted | M68_T25 | RevisionMatches | |
| Scheduled | Scheduled | M68_T26 | RevisionMatches | |
| Due | Due | M68_T26 | RevisionMatches | |
| Assigned | Assigned | M68_T26 | RevisionMatches | |
| InProgress | InProgress | M68_T26 | RevisionMatches | |
| Waiting | Waiting | M68_T26 | RevisionMatches | |
| Submitted | Accepted | M68_T26 | RevisionMatches | |
| Accepted | Accepted | M68_T26 | RevisionMatches | |
| Closed | Closed | M68_T26 | RevisionMatches | |
| Overdue | Overdue | M68_T26 | RevisionMatches | |
| Waived | Waived | M68_T26 | RevisionMatches | |
| Scheduled | Scheduled | M68_T27 | RevisionMatches | |
| Due | Due | M68_T27 | RevisionMatches | |
| Assigned | Assigned | M68_T27 | RevisionMatches | |
| InProgress | InProgress | M68_T27 | RevisionMatches | |
| Waiting | Waiting | M68_T27 | RevisionMatches | |
| Submitted | Submitted | M68_T27 | RevisionMatches | |
| Accepted | Accepted | M68_T27 | RevisionMatches | |
| Closed | Closed | M68_T27 | RevisionMatches | |
| Overdue | Overdue | M68_T27 | RevisionMatches | |
| Waived | Waived | M68_T27 | RevisionMatches | |
| Closed | Closed | M68_T28 | RevisionMatches | |
| Waived | Waived | M68_T28 | RevisionMatches | |
| Assigned | Due | M68_T29 | RevisionMatches | |
| InProgress | Due | M68_T29 | RevisionMatches | |
| Waiting | Due | M68_T29 | RevisionMatches | |
| Scheduled | Scheduled | M68_T30 | RevisionMatches | |
| Scheduled | Scheduled | M68_T31 | RevisionMatches | |
| Due | Due | M68_T31 | RevisionMatches | |
| Assigned | Assigned | M68_T31 | RevisionMatches | |
| InProgress | InProgress | M68_T31 | RevisionMatches | |
| Waiting | Waiting | M68_T31 | RevisionMatches | |
| Submitted | Submitted | M68_T31 | RevisionMatches | |
| Accepted | Accepted | M68_T31 | RevisionMatches | |
| Closed | Closed | M68_T31 | RevisionMatches | |
| Overdue | Overdue | M68_T31 | RevisionMatches | |
| Waived | Waived | M68_T31 | RevisionMatches | |
| Scheduled | Scheduled | M68_T32 | RevisionMatches | |
| InProgress | Assigned | M68_T33 | RevisionMatches | |
| Waiting | Assigned | M68_T33 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 33 decision rows, 10 states and 75 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
