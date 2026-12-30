---
id: M55
title: "Event ingestion and replay"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E238
    type: raises
  - target: ix://agent-ix/ix-board/E240
    type: raises
  - target: ix://agent-ix/ix-board/E444
    type: raises
  - target: ix://agent-ix/ix-board/E237
    type: raises
  - target: ix://agent-ix/ix-board/E239
    type: raises
  - target: ix://agent-ix/ix-board/E241
    type: raises
---
# M55. Event ingestion and replay

New SPEC for SWM-1565. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board factory journal (`factory/event.rs`, `model.rs`, `fold.rs`, `advance.rs`, `ingest/`). **Subject:** one source stream (plan, repo, tracker, review, build, token, lane, controller, factory, log; plus relay receipts, relay activity and ix-flow) or one replay interval. **Spec home:** `ix-board/spec/machines/event-journal/`. **Initial:** Open. **Terminal:** Stopped (a completed replay, or a retired stream).

The states Reading to Folding are the fixed order of work on one batch of input. Current is the resting state.

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Reading: input available
    Current --> Reading: input available
    Reading --> Validating: batch read
    Reading --> Gap: E238
    Validating --> Deduplicating: valid
    Validating --> Conflict: E003
    Validating --> Deduplicating: E444 rejected item skipped
    Deduplicating --> Appending: new events
    Deduplicating --> Current: all duplicates with committed projection/move receipts
    Appending --> Folding: E240
    Appending --> Current: append failed, cursor unchanged
    Folding --> Current: E237
    Gap --> Resuming: repair read
    Resuming --> Reading: E239
    Conflict --> Resuming: E009
    Current --> Replaying: E445
    Open --> Replaying: E445
    Replaying --> Stopped: E241
    Current --> Stopped: stream retired
    Stopped --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M55-T01 | Open, Current | any catalogue event or provider record arriving from the stream's source adapter | Ingestion controller | stream cursor (M54) is Committed or Reading | Reading | Read one bounded batch from the cursor | none |
| M55-T02 | Reading | batch read | Ingestion controller | G55.3 | Validating | none | none |
| M55-T03 | Reading | E238 `source.gap_detected` | Ingestion controller | G55.3 false: sequence or interval missing, or the source read failed (E228) | Gap | Append the gap as a journal fact; dependent projections are marked incomplete for the interval | E238, E240 |
| M55-T04 | Validating | (per event) | Journal | G55.1, G55.2, G55.5 | Deduplicating | Decode through the versioned decoder into the catalogue event (mapping below) | none |
| M55-T05 | Validating | E444 `journal.event_rejected` | Journal | G55.1 false (unknown kind for that source) or G55.2 false (producer not permitted for the kind) or G55.5 false (unknown model revision) | Deduplicating for the rest of the batch | The rejected record is kept in a rejected-input table with its cause; it is never appended and never moves a case | E444 |
| M55-T06 | Validating | E003 `evidence.conflicted` | Journal | same event ID with different content, or two sources disagree about one subject revision | Conflict | Append the conflict as a journal fact; stop advancing this stream; other streams continue | E003, E240, E211 |
| M55-T07 | Deduplicating | (per event) | Journal | G55.4 (event ID not yet appended) | Appending | none | none |
| M55-T08 | Deduplicating | (per event) | Journal | G55.4 false for every event in the batch | Current | Cursor advances only after every duplicate has committed projection/move receipts (G55.6); otherwise T24 resumes missing folds; no repeated grant/effect | E237 |
| M55-T09 | Appending | E240 `journal.event_appended` | Journal | G55.6 | Folding | One transaction: append events with sequence and model revision | E240 per event |
| M55-T10 | Appending | append transaction failed | Journal | none | Current | Cursor unchanged; the batch is read again next time | none |
| M55-T11 | Folding | (per appended event) | Journal fold | the owning machine's transition function accepts (T3 12.3) | Folding | Apply the returned next state to the case projection; record the process move | E161 where the move is a case move |
| M55-T12 | Folding | (per appended event) | Journal fold | the transition function rejects (no legal row for state and event) | Folding | The event stays in the journal as a fact; no move; a divergence is opened in M32 | E211 |
| M55-T13 | Folding | E237 `source.cursor_committed` | Ingestion controller | every event of the batch folded or rejected; G55.6 | Current | Same transaction as the last projection write: advance the stream cursor | E237 |
| M55-T14 | Folding | process interrupted | (recovery at next start) | cursor not advanced | Current | Resume any uncommitted folds by event/move identity before duplicate-only cursor advancement | none |
| M55-T15 | Gap | repair read started (M54-T13 or T14) | Ingestion controller | none | Resuming | none | none |
| M55-T16 | Resuming | E239 `source.resumed` | Ingestion controller | repaired coverage is complete for the missing interval | Reading | Append the resume fact; clear the incomplete mark for the interval | E239, E240 |
| M55-T17 | Resuming | E228 | Source adapter | repair read failed | Gap | Gap stays open and visible | none |
| M55-T18 | Conflict | E009 `effect.reconciled` | Reconciliation controller (M32) | the conflict has a recorded verified outcome | Resuming | Append the outcome; resume from the conflicting position | E240 |
| M55-T19 | Open, Current | E445 `journal.replay_requested` | Operator, qualification harness (M76) or Board start-up | interval and model revision pinned | Replaying | Read the journal only; build a separate projection; no live effect, no intent, no cursor change | none |
| M55-T20 | Replaying | E241 `journal.replay_completed` | Journal | whole interval read | Stopped | Return the projection and its coverage; compare with the live projection when asked | E241 |
| M55-T21 | Replaying | E238 or journal read failure | Journal | interval incomplete | Stopped | Result carries partial coverage; it is not a reproduced history | E241 with coverage partial |
| M55-T22 | Current | stream retired (source removed from the program) | Program owner | none | Stopped | Cursor kept as history | none |
| M55-T23 | Open, Current | E001 `evidence.observed`, E002, E004 to E008 | Owning adapters | as T04 | Reading | These are appended like any other event; E004 to E008 are folded by M31 | E240 |

| M55-T24 | Folding, Appending | E240 recovery | Journal recovery | event appended but projection/cursor application not proven committed | Folding | Resume missing folds by event and accepted-move identity; never skip projection solely because event is already appended | none |
| M55-T25 | Reading, Validating, Deduplicating, Appending, Folding, Replaying | E228 cancelled | Ingestion or replay supervisor | explicit run cancellation | Current | Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage | none |
| M55-T26 | any | E240 concurrent writer | Journal | expected stream/case revision stale | unchanged | Refuse commit; reload committed facts before bounded retry; no overwrite | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G55.1 | The event kind is in the closed list for its source (`EventKind::parse(source, name)` today; the catalogue after decoding) | Model revision's event list | Reject (T05) |
| G55.2 | The producer identity is the one the catalogue names for that event | Event envelope (T3 4.2) | Reject |
| G55.3 | The batch continues the stream's order with no missing sequence or interval | Stream cursor (M54) | Gap |
| G55.4 | No event with this event ID is in the journal | Journal index | Treat as duplicate only on an exact content match; otherwise Conflict |
| G55.5 | The subject is exact (kind, ID, revision) and the model revision is known to this build | Envelope; built-in model list | Reject |
| G55.6 | Append, projection write and cursor advance are atomic for the batch | Journal store transaction | Do not advance |

## Decoding existing protocols into the catalogue

T3 6.14 says each existing protocol is kept and translated. This is the translation as far as the material decides it. "Discriminator" means the decoder needs a payload field to pick the event.

**Board `factory::EventKind` (48 kinds, `factory/model.rs`):**

| Source | Existing kind | Catalogue event | Note |
|---|---|---|---|
| plan | `item_added` | E026 `plan.item_added` | |
| plan | `activity_recorded` | E001 `evidence.observed` | fact key `plan.activity`; it records a fact and moves nothing |
| plan | `handoff_recorded` | E001 | typed before/after is evidence; action/adoption mapping remains unqualified (D079) |
| plan | `moved` | E161 `turn.move_recorded` | historic moves decode to the specific E038 to E049 by target state |
| plan | `assigned` | E039 `change.assigned` | |
| plan | `order_set` | E027 `plan.order_set` | |
| plan | `waits_set` | E028 `plan.constraints_set` | discriminator: waits |
| plan | `radius_set` | E028 | discriminator: radius |
| plan | `verify_set` | E028 | discriminator: verification |
| plan | `dispatch_recorded` | E217 `batch.dispatched` | FR-088 binds batch, lane and stage; no child E154 (D080) |
| plan | `reconciled` | E009 `effect.reconciled` | |
| plan | `hold_set` | E030 `plan.hold_changed` | discriminator: set |
| plan | `hold_released` | E030 | discriminator: released |
| plan | `record_taken_back` | E049 `change.returned` | with E078 `assignment.withdrawn` when an assignment existed |
| repo | `pull_opened` | E185 | |
| repo | `draft_changed` | E186 | |
| repo | `pushed` | E187 | |
| repo | `pull_merged` | E201 | |
| repo | `pull_closed` | E188 `repo.status_changed` | discriminator: PR status closed |
| repo | `conflict_changed` | E188 | discriminator: conflict |
| repo | `checks_changed` | E188 | discriminator: checks |
| tracker | `ticket_state_changed` | E001 | typed tracker evidence |
| tracker | `blocker_added` | E028 | plan-constraint change |
| tracker | `blocker_removed` | E028 | plan-constraint change |
| tracker | `ticket_closed` | E205 | |
| review | `review_requested` | E189 | |
| review | `review_recorded` | E191 | |
| review | `disposition_recorded` | E193 or E195 | discriminator: author role (lead or coder proposes; reviewer disposes) |
| build | `queued` | E163 | |
| build | `admitted` | E164 | |
| build | `started` | E169 | |
| build | `ended` | E165 | keeps outcome and the ran flag |
| build | `capacity_sampled` | E080 | |
| token | `usage_recorded` | E260 `measurement.collected` | |
| lane | `assigned` | E073 `assignment.committed` | |
| lane | `turn_ended` | E068 | |
| lane | `went_quiet` | E070 `lane.activity_boundary` | |
| controller | `merge_observed` | E006 `effect.confirmed` | the merge fact itself is E201 from the repo source |
| controller | `close_observed` | E006 | the close fact itself is E205 from the tracker source |
| factory | `forecast_issued` | E257 | |
| factory | `operation_forecast_issued` | E257 | discriminator: operation forecast |
| factory | `forecast_voided` | E259 | |
| factory | `intervention_applied` | E268 | |
| factory | `intervention_outcome` | E270 or E269/E001 | helped -> E270 helped; did_not -> E270 did_not_help; not_yet_measurable -> E269 if complete measurement evidence, else inert E001; never terminal before declared window |
| factory | `round_recorded` | E269 or E001 | E269 only per identified measured intervention with complete evidence; otherwise inert E001; never an M07 pass receipt (D081) |
| log | `source_gap` | E238 | |
| log | `source_resumed` | E239 | |
| log | `source_conflict` | E003 | |

**Relay receipts (`relay-core` receipts, ten outcomes):** Queued to E094; AttemptStarted to E096; Delivered to E098; Acknowledged to E102; Acted to E105; TimedOut to E103; Requeued to E100; Redelivered to E100 with the redelivery flag, same original message ID; DeadLettered to E104; Removed to E140.

**Relay activity (`ActivityKind`):** PreTool to E128; PostTool to E129; Prompt to E067; Blocked to E069 (open); Idle to E070; Stop to E209 and, when the turn ends, E068; SessionStart to E065; SessionEnd to E066.

**Build events:** as the build rows above. **ix-flow:** its ten kinds are E284 to E293 one to one. **Journal events:** the three `log` rows.

Decoders are versioned. A decoder may only produce an event the current model declares; a historic name with no current event decodes to E001 with a typed fact key, never to a move.

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Ingest schedule per stream | M57 cadence | E244, which leads to T01 |
| Open-gap age | M55 | E248 `schedule.overdue` to M14 when a gap outlives its declared bound |

## Behavioral invariants

1. Replaying an already processed event cannot spend another grant or repeat an effect (T3 4.2).
2. The journal is append-only; a correction is a new event.
3. The cursor advances only with the batch's appended events and projections, in one transaction.
4. Folding calls the owning machine's transition function and has no rules of its own.
5. A gap or conflict in one stream does not stop other streams and does not become empty history.
6. A replay has no authority to issue a live move.

## Existing code

| Code | Disposition |
|---|---|
| `factory/event.rs`, `factory/model.rs` `EventKind` and event identity (audit 02 row 24: the only closed event list in the tool) | Kept; becomes the decoder table above |
| `factory/fold.rs`, `advance.rs`, replay (audit row 25: no machine, kb packs) | Kept as the deterministic mechanism; changed to call declared transition functions |
| `factory/ingest/` adapters and cursors (audit row 26) | Kept behind M54; raw `gh` calls gain the common budget |
| `ingest.rs` `Phase` (Queued, Admitted, Started, Ended) | Kept as the build-stream decoder input; it is not this machine's state |
| `factory/stream.rs` watched transactions | Kept; retries bounded |
| `coord-events` stream from Relay | Kept as an input stream |
| Flow check, snapshot, replay over rule packs | Kept; replay uses T19 to T21 |

## Checks

- Reachable: Open initial; Reading T01; Validating T02; Deduplicating T04; Appending T07; Folding T09; Current T13; Gap T03; Resuming T15; Conflict T06; Replaying T19; Stopped T20.
- Every non-terminal state has an exit.
- T3 lists E001 to E009, E237 to E242 and all domain receipts. Used: E001 to E009 (as inputs, T23; E003 and E009 also as moves), E237 to E241. E242 `observation.publication_decided` belongs to M56 and moves nothing here; drop it from this list.
- New: E444, E445.



## Authority dispositions

D079: FR-088 Kinds gives program-scoped editor, revision, typed before/after handoffs; it does not certify responsibility adoption. Decode as inert E001 with fact_key plan.handoff until a qualified versioned semantic action mapping supplies the exact authority and receipt for E073–E078/E105. D080: dispatch_recorded is explicitly batch, lane and stage(spec|code), legacy default code; decode E217, preserving stage. It never establishes E154 child custody. D081: factory.round_recorded is factory improvement-round evidence; decode E269 only for its explicitly identified intervention with before/after coverage, otherwise retain inert E001 round evidence; it never settles an M07 pass. D085: rejected input and conflicts link to M32 divergence, without a second operator surface.

## Input and output closure

Catalogue events named in rows: E001, E002, E003, E004, E008, E009, E161, E211, E228, E237, E238, E239, E240, E241, E444, E445. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| batch_identity | String | 0..1 |  |
| append_checkpoint | String | 0..1 |  |
| projection_checkpoint | String | 0..1 |  |
| committed_cursor | String | 0..1 |  |
| accepted_move_receipts | String | 0..1 |  |
| pinned_model_revision | String | 0..1 |  |
| known_at | Timestamp | 0..1 |  |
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

### M55_T01

Event: any catalogue event or provider record arriving from the stream's source adapter. Actor: Ingestion controller. Guard: stream cursor (M54) is Committed or Reading; exact evidence and authority are in Guards and Authority dispositions. Effects: Read one bounded batch from the cursor. Emitted: none.

Pre: RevisionMatches

### M55_T02

Event: batch read. Actor: Ingestion controller. Guard: G55.3; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M55_T03

Event: E238 `source.gap_detected`. Actor: Ingestion controller. Guard: G55.3 false: sequence or interval missing, or the source read failed (E228); exact evidence and authority are in Guards and Authority dispositions. Effects: Append the gap as a journal fact; dependent projections are marked incomplete for the interval. Emitted: E238, E240.

Pre: RevisionMatches

### M55_T04

Event: (per event). Actor: Journal. Guard: G55.1, G55.2, G55.5; exact evidence and authority are in Guards and Authority dispositions. Effects: Decode through the versioned decoder into the catalogue event (mapping below). Emitted: none.

Pre: RevisionMatches

### M55_T05

Event: E444 `journal.event_rejected`. Actor: Journal. Guard: G55.1 false (unknown kind for that source) or G55.2 false (producer not permitted for the kind) or G55.5 false (unknown model revision); exact evidence and authority are in Guards and Authority dispositions. Effects: The rejected record is kept in a rejected-input table with its cause; it is never appended and never moves a case. Emitted: E444.

Pre: RevisionMatches

### M55_T06

Event: E003 `evidence.conflicted`. Actor: Journal. Guard: same event ID with different content, or two sources disagree about one subject revision; exact evidence and authority are in Guards and Authority dispositions. Effects: Append the conflict as a journal fact; stop advancing this stream; other streams continue. Emitted: E003, E240, E211.

Pre: RevisionMatches

### M55_T07

Event: (per event). Actor: Journal. Guard: G55.4 (event ID not yet appended); exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M55_T08

Event: (per event). Actor: Journal. Guard: G55.4 false for every event in the batch; exact evidence and authority are in Guards and Authority dispositions. Effects: Cursor advances only after every duplicate has committed projection/move receipts (G55.6); otherwise T24 resumes missing folds; no repeated grant/effect. Emitted: E237.

Pre: RevisionMatches

### M55_T09

Event: E240 `journal.event_appended`. Actor: Journal. Guard: G55.6; exact evidence and authority are in Guards and Authority dispositions. Effects: One transaction: append events with sequence and model revision. Emitted: E240 per event.

Pre: RevisionMatches

### M55_T10

Event: append transaction failed. Actor: Journal. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Cursor unchanged; the batch is read again next time. Emitted: none.

Pre: RevisionMatches

### M55_T11

Event: (per appended event). Actor: Journal fold. Guard: the owning machine's transition function accepts (T3 12.3); exact evidence and authority are in Guards and Authority dispositions. Effects: Apply the returned next state to the case projection; record the process move. Emitted: E161 where the move is a case move.

Pre: RevisionMatches

### M55_T12

Event: (per appended event). Actor: Journal fold. Guard: the transition function rejects (no legal row for state and event); exact evidence and authority are in Guards and Authority dispositions. Effects: The event stays in the journal as a fact; no move; a divergence is opened in M32. Emitted: E211.

Pre: RevisionMatches

### M55_T13

Event: E237 `source.cursor_committed`. Actor: Ingestion controller. Guard: every event of the batch folded or rejected; G55.6; exact evidence and authority are in Guards and Authority dispositions. Effects: Same transaction as the last projection write: advance the stream cursor. Emitted: E237.

Pre: RevisionMatches

### M55_T14

Event: process interrupted. Actor: (recovery at next start). Guard: cursor not advanced; exact evidence and authority are in Guards and Authority dispositions. Effects: Resume any uncommitted folds by event/move identity before duplicate-only cursor advancement. Emitted: none.

Pre: RevisionMatches

### M55_T15

Event: repair read started (M54-T13 or T14). Actor: Ingestion controller. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M55_T16

Event: E239 `source.resumed`. Actor: Ingestion controller. Guard: repaired coverage is complete for the missing interval; exact evidence and authority are in Guards and Authority dispositions. Effects: Append the resume fact; clear the incomplete mark for the interval. Emitted: E239, E240.

Pre: RevisionMatches

### M55_T17

Event: E228. Actor: Source adapter. Guard: repair read failed; exact evidence and authority are in Guards and Authority dispositions. Effects: Gap stays open and visible. Emitted: none.

Pre: RevisionMatches

### M55_T18

Event: E009 `effect.reconciled`. Actor: Reconciliation controller (M32). Guard: the conflict has a recorded verified outcome; exact evidence and authority are in Guards and Authority dispositions. Effects: Append the outcome; resume from the conflicting position. Emitted: E240.

Pre: RevisionMatches

### M55_T19

Event: E445 `journal.replay_requested`. Actor: Operator, qualification harness (M76) or Board start-up. Guard: interval and model revision pinned; exact evidence and authority are in Guards and Authority dispositions. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emitted: none.

Pre: RevisionMatches

### M55_T20

Event: E241 `journal.replay_completed`. Actor: Journal. Guard: whole interval read; exact evidence and authority are in Guards and Authority dispositions. Effects: Return the projection and its coverage; compare with the live projection when asked. Emitted: E241.

Pre: RevisionMatches

### M55_T21

Event: E238 or journal read failure. Actor: Journal. Guard: interval incomplete; exact evidence and authority are in Guards and Authority dispositions. Effects: Result carries partial coverage; it is not a reproduced history. Emitted: E241 with coverage partial.

Pre: RevisionMatches

### M55_T22

Event: stream retired (source removed from the program). Actor: Program owner. Guard: none; exact evidence and authority are in Guards and Authority dispositions. Effects: Cursor kept as history. Emitted: none.

Pre: RevisionMatches

### M55_T23

Event: E001 `evidence.observed`, E002, E004 to E008. Actor: Owning adapters. Guard: as T04; exact evidence and authority are in Guards and Authority dispositions. Effects: These are appended like any other event; E004 to E008 are folded by M31. Emitted: E240.

Pre: RevisionMatches

### M55_T24

Event: E240 recovery. Actor: Journal recovery. Guard: event appended but projection/cursor application not proven committed; exact evidence and authority are in Guards and Authority dispositions. Effects: Resume missing folds by event and accepted-move identity; never skip projection solely because event is already appended. Emitted: none.

Pre: RevisionMatches

### M55_T25

Event: E228 cancelled. Actor: Ingestion or replay supervisor. Guard: explicit run cancellation; exact evidence and authority are in Guards and Authority dispositions. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emitted: none.

Pre: RevisionMatches

### M55_T26

Event: E240 concurrent writer. Actor: Journal. Guard: expected stream/case revision stale; exact evidence and authority are in Guards and Authority dispositions. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| Open | Initial. Meaning and obligations defined by Transition decisions. |
| Reading | Meaning and obligations defined by Transition decisions. |
| Current | Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Gap | Meaning and obligations defined by Transition decisions. |
| Deduplicating | Meaning and obligations defined by Transition decisions. |
| Conflict | Meaning and obligations defined by Transition decisions. |
| Appending | Meaning and obligations defined by Transition decisions. |
| Folding | Meaning and obligations defined by Transition decisions. |
| Resuming | Meaning and obligations defined by Transition decisions. |
| Replaying | Meaning and obligations defined by Transition decisions. |
| Stopped | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Open | Reading | M55_T01 | RevisionMatches | |
| Current | Reading | M55_T01 | RevisionMatches | |
| Reading | Validating | M55_T02 | RevisionMatches | |
| Reading | Gap | M55_T03 | RevisionMatches | |
| Validating | Deduplicating | M55_T04 | RevisionMatches | |
| Validating | Deduplicating | M55_T05 | RevisionMatches | |
| Validating | Conflict | M55_T06 | RevisionMatches | |
| Deduplicating | Appending | M55_T07 | RevisionMatches | |
| Deduplicating | Current | M55_T08 | RevisionMatches | |
| Appending | Folding | M55_T09 | RevisionMatches | |
| Appending | Current | M55_T10 | RevisionMatches | |
| Folding | Folding | M55_T11 | RevisionMatches | |
| Folding | Folding | M55_T12 | RevisionMatches | |
| Folding | Current | M55_T13 | RevisionMatches | |
| Folding | Current | M55_T14 | RevisionMatches | |
| Gap | Resuming | M55_T15 | RevisionMatches | |
| Resuming | Reading | M55_T16 | RevisionMatches | |
| Resuming | Gap | M55_T17 | RevisionMatches | |
| Conflict | Resuming | M55_T18 | RevisionMatches | |
| Open | Replaying | M55_T19 | RevisionMatches | |
| Current | Replaying | M55_T19 | RevisionMatches | |
| Replaying | Stopped | M55_T20 | RevisionMatches | |
| Replaying | Stopped | M55_T21 | RevisionMatches | |
| Current | Stopped | M55_T22 | RevisionMatches | |
| Open | Reading | M55_T23 | RevisionMatches | |
| Current | Reading | M55_T23 | RevisionMatches | |
| Appending | Folding | M55_T24 | RevisionMatches | |
| Folding | Folding | M55_T24 | RevisionMatches | |
| Reading | Current | M55_T25 | RevisionMatches | |
| Validating | Current | M55_T25 | RevisionMatches | |
| Deduplicating | Current | M55_T25 | RevisionMatches | |
| Appending | Current | M55_T25 | RevisionMatches | |
| Folding | Current | M55_T25 | RevisionMatches | |
| Replaying | Current | M55_T25 | RevisionMatches | |
| Open | Open | M55_T26 | RevisionMatches | |
| Reading | Reading | M55_T26 | RevisionMatches | |
| Current | Current | M55_T26 | RevisionMatches | |
| Validating | Validating | M55_T26 | RevisionMatches | |
| Gap | Gap | M55_T26 | RevisionMatches | |
| Deduplicating | Deduplicating | M55_T26 | RevisionMatches | |
| Conflict | Conflict | M55_T26 | RevisionMatches | |
| Appending | Appending | M55_T26 | RevisionMatches | |
| Folding | Folding | M55_T26 | RevisionMatches | |
| Resuming | Resuming | M55_T26 | RevisionMatches | |
| Replaying | Replaying | M55_T26 | RevisionMatches | |
| Stopped | Stopped | M55_T26 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 26 decision rows, 12 states and 46 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
