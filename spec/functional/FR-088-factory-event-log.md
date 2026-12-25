---
id: FR-088
title: Keep one versioned, append-only log of the factory's events and replay it
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1160
---
# FR-088: Keep one versioned, append-only log of the factory's events and replay it

## Description

`ix-board factory` SHALL keep, for each program, one append-only log of typed events, `factory-event/1`, that holds every fact about the program's work that a read model needs: what the plan says, what the code host, tracker, review records, build service, token collector and lanes did, and what the factory itself issued (forecasts, interventions). A read model ([FR-090](./FR-090-factory-read-models.md)) is a pure fold of the log. Nothing a read model derives is stored, apart from a cache that can be deleted without loss.

Each source keeps its own durable record, and the log is the normalised union of them: the plan keeps its history in the program document, ix-build its `builds.jsonl`, the collector its token records, the tracker its review comments. The log copies no source's record. It holds an event naming the source record by its id.

`ix-board flow history` (the former FR-078) and `flow watch` (the former FR-074) are replaced by `factory ingest`. Their separate observation logs are deleted: a past state is a replay of events whose times the sources recorded, not a second derivation.

## Behavior

### The event

An event is one JSON object on one line, at most 64 KiB:

| Field | Type | Meaning |
|-------|------|---------|
| `format` | text | `factory-event/1` |
| `id` | `EventId` | `<source>:<source_id>`: the source and the id the source gives the fact. The log's identity and dedupe key. |
| `source` | `Source` | `plan`, `repo`, `tracker`, `review`, `build`, `token`, `lane`, `controller`, `factory` or `log` |
| `host` | text | the host the fact came from; absent for a source that is not on a host |
| `kind` | `EventKind` | one kind of the table below; each has its own payload type |
| `subject` | `Subject` | what the event is about: `program`, `change`, `batch`, `landing_group`, `pull_request`, `build`, `review`, `lane`, `host`, `forecast`, `intervention`, each with its typed id |
| `related` | list of `Subject` | other things it names, such as the tickets a shared build served |
| `event_time` | RFC 3339 or null | when it happened, as the source recorded it |
| `time_quality` | `exact`, `observed_after`, `unknown` | `exact` when the source recorded the time; `observed_after` when the fact was seen after it happened and the time is the earliest the source allows; `unknown` with a null `event_time` |
| `observed_time` | RFC 3339 | when ingest appended it; set by the log, never by the source |
| `payload` | object | the kind's typed payload |

An event with a field the format does not name, a kind it does not know, a payload that does not match its kind, or another `format` is refused whole with a stable code ([FR-089](./FR-089-factory-model-and-contracts.md)). No field is defaulted.

### Kinds

| Source | Kinds |
|--------|-------|
| `plan` | `item_added`, `moved` (operation, `from`, `to`, guard not checked), `assigned`, `order_set`, `waits_set`, `radius_set`, `verify_set`, `dispatch_recorded`, `reconciled`, `hold_set`, `hold_released` |
| `repo` | `pull_opened`, `draft_changed`, `pushed` (head), `pull_merged`, `pull_closed`, `conflict_changed`, `checks_changed` |
| `tracker` | `ticket_state_changed`, `blocker_added`, `blocker_removed`, `ticket_closed` |
| `review` | `review_requested`, `review_recorded` (pull request, head, method, verdict, findings), `disposition_recorded` |
| `build` | `queued`, `admitted`, `started`, `ended` (outcome, failure code), `capacity_sampled` ([ix-build FR-023, FR-024](https://github.com/agent-ix/ix-build)) |
| `token` | `usage_recorded` (series, role, model, counts) |
| `lane` | `assigned`, `turn_ended`, `went_quiet` |
| `controller` | `merge_observed`, `close_observed` |
| `factory` | `forecast_issued`, `intervention_proposed`, `intervention_applied`, `intervention_outcome`, `round_recorded` |
| `log` | `source_gap`, `source_resumed`, `source_conflict` |

### Ingest

`ix-board factory ingest --program <P> [--source <name>]… [--since <duration>]` reads each named source (all configured ones by default) from where it lives, turns each new fact into an event, and appends it. It is the only writer. It takes one lock on the log, so a second ingest waits.

A source's facts are read by an adapter that ix-board owns and that defines no state of its own. `--since` makes an adapter read a source's history as well as its new facts. A fact the source gives a time for is appended with that time and `exact`, so a rebuilt past is not a guess.

A fact whose `id` is in the log with the same payload is dropped and counted as a duplicate. The same `id` with another payload is not appended over the first: a `source_conflict` event names both, the first stays, and the reading is reported. A source that cannot be read gives a `source_gap` event (the source, since when, the code) once, and a `source_resumed` event when it is read again.

### Replay

Events are folded in the order of `event_time`, then `observed_time`, then `id`. An event with a null time is folded after those with a time of the same subject, is used for state, and is used for no duration. Replay up to a time `T` (`--at`) takes the events whose `event_time` is not after `T` and whose `observed_time` is not after the cut-off (`--known-at`, default now), so what was known then can be told from what is known now.

The same log gives the same output, byte for byte.

A **late event** is one whose `event_time` is before an event of the same subject that is already in the log. It is appended and changes the replay. A fold names the late events that changed a result, with the delay.

A **missing event** is a gap. A stay that overlaps a `source_gap` of a source that could end it is `incomplete`, and an incomplete stay is left out of every duration sample ([FR-091](./FR-091-forecasts-and-resource-scheduling.md)).

### Moves from events

The fold makes the moves the declared lifecycles allow ([FR-075](./FR-075-stored-plan.md)). A lifecycle move names its operation and guard ([FR-075](./FR-075-stored-plan.md)); the rule pack of the lifecycle names, for each operation, the event kinds that trigger it (`on`, as `<source>.<kind>`; none means only a command or a person makes it), in `flow-rule-pack/2` of the knowledge base. For an event, the fold finds a move of the subject's lifecycle from the subject's state whose trigger names the event's kind and whose guard holds on the facts as they are after it. No such move leaves the state as it is and records why: no move from the state, or the guard that did not hold.

A fact seen after the state it follows is a **late discovery**. The pack declares it in `late_discovery`: the operation, the states it may be made from, the state it leads to and the events that show it. It is outside the proven path of the lifecycle: it records an outcome and does not decide one, and a rule broken by the state it reaches (a merge without a review) is a finding. The fold makes that one move when no declared move of the lifecycle applies, marks it `observed_after`, and makes no intermediate move. A pack that declares none leaves the item where it is, and the read model shows the disagreement ([FR-090](./FR-090-factory-read-models.md)).

An approval is never inferred. A review, a pass of a test or a merge is a move only when its own event is in the log at the head it names; a `pushed` event at another head clears the test and the review facts, as the pack's operations say.

### Writing back

The fold only reads. `ix-board factory advance --program <P>` makes the plan's recorded state follow the fold by making through the plan's own commands the moves the fold made and the plan lacks, and only while the program's `[factory] advance` is set. It is off by default. It sends no assignment, writes to no tracker and starts no build. A replay in which a case of the lifecycle's pack fails keeps it off: `advance` refuses and names the case.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | done |
| 1 | done, and a source was not read |
| 2 | refused: `advance` is off or a replay case fails |
| 3 | an unknown program, source, pack or lifecycle |
| 4 | the log or a source file cannot be read or written, or an event was refused |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-088-AC-1 | An event with an unknown field, an unknown kind, a payload of another kind or another `format` is refused with its stable code and line, and nothing of that line is appended. | Test |
| FR-088-AC-2 | A fact ingested twice, also from two hosts or two runs, gives one event; the same `id` with another payload gives a `source_conflict` event and leaves the first. | Test |
| FR-088-AC-3 | `event_time` and `observed_time` are both kept; `observed_time` is set by the log, and a source cannot set it. | Test |
| FR-088-AC-4 | The same log gives the same replay bytes; `--at` and `--known-at` give the state at that time as known at that time. | Test |
| FR-088-AC-5 | A late event is appended, changes the replay, and is listed with its delay. | Test |
| FR-088-AC-6 | A source that could not be read gives one `source_gap` and one `source_resumed`; a stay that overlaps the gap is `incomplete` and counted in no duration. | Test |
| FR-088-AC-7 | A move is made only when a move of the lifecycle from the state names the event's kind and its guard holds; otherwise the state stays and the reason is listed. | Test |
| FR-088-AC-8 | A merge seen while the change is Planned makes the one `late_discovery` move the pack declares, marked `observed_after`, with no intermediate move and no approval; with no such declaration the item stays and the disagreement is listed. | Test |
| FR-088-AC-9 | A push at another head clears the tested and reviewed facts of the change and the batch before any later merge move is judged. | Test |
| FR-088-AC-10 | An event with a null `event_time` is used for state and for no duration. | Test |
| FR-088-AC-11 | `ingest --since` writes the facts a source dates with their own times and `exact`, and rebuilds the same events a live ingest would have written. | Test |
| FR-088-AC-12 | `advance` makes only moves the fold made, through the plan's commands; it sends no assignment, writes to no tracker, starts no build; it is refused while it is off or a replay case fails. | Test |
| FR-088-AC-13 | Two concurrent ingests append each event once and leave the log with whole lines. | Test |

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the plan and its commands.
- [FR-071](./FR-071-flow-check.md), the rule packs and the evaluator the guards run on.
- [FR-089](./FR-089-factory-model-and-contracts.md), the shared types and error codes.
