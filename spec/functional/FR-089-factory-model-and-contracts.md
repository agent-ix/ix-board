---
id: FR-089
title: Give each factory concept one owner, one shared type and one versioned contract
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
provenance:
  source: SWM-1160
---
# FR-089: Give each factory concept one owner, one shared type and one versioned contract

## Description

The factory's concepts SHALL each have one owner, one Rust type in the ix-board library, one lifecycle where they have states, and one versioned contract wherever they cross a boundary. Writer and reader of a contract use the same declared type; a second struct with the same members is a defect. Every contract rejects unknown fields and reports failure as a stable code. This requirement is the model; [FR-088](./FR-088-factory-event-log.md) is the log, [FR-090](./FR-090-factory-read-models.md) the views, [FR-091](./FR-091-forecasts-and-resource-scheduling.md) the forecasts and [FR-092](./FR-092-stalls-and-interventions.md) the interventions.

## Behavior

### Concepts and owners

States are never defined here or in ix-board. A lifecycle is a record of the knowledge base (`kb`) and ix-board reads it ([FR-075](./FR-075-stored-plan.md)).

| Concept | Owner | Identity | Lifecycle (kb) | Kept, replaced or new |
|---------|-------|----------|----------------|------------------------|
| Program | ix-board program document ([FR-019](./FR-019-program-scope-check.md)) | `ProgramId` | none | kept |
| Plan | the program document | program and revision | none | kept; the plan keeps the intent, and its commands append the plan's events to the log: the plan holds no history and no states; `eligibility` and `flow batch-report` read plan events from the log ([FR-088](./FR-088-factory-event-log.md)) |
| Change (one ticket in one repository) | the plan | `Ticket` | `SM-CODE-FACTORY-CHANGE` | kept; gains triggers |
| Batch | the plan | `BatchName` | `SM-CODE-FACTORY-BATCH` | kept; gains triggers |
| Landing group (merge queue) | the plan | `GroupName` | `SM-CODE-FACTORY-LANDING-GROUP` | kept; gains triggers |
| Wave | derived from batch waits | none | none | derived, never stored |
| Lane | the program's roster ([FR-034](./FR-034-fleet-lane-status.md)) | `LaneName` | none; its activity is a fold | kept |
| Host | ix-build ([FR-024](https://github.com/agent-ix/ix-build)) | `HostName` | none | kept; capacity becomes events |
| Build | ix-build | `BuildRef` (store id, request id) | `SM-CODE-FACTORY-BUILD` | kept; its phases become a declared lifecycle |
| Review | the review record on the ticket ([FR-066](./FR-066-review-post.md)) | `ReviewRef` (repository, number, head, method, record id) | `SM-CODE-FACTORY-REVIEW` | kept; gains a lifecycle |
| Token usage | the collector ([FR-065](./FR-065-retro-cost-per-pr.md)) | `TokenSeries` (labels, `born`) | none | kept; names its tickets and host |
| Hold or wait | the plan's item status | item and since | in each lifecycle | kept |
| Forecast | the forecast store ([FR-091](./FR-091-forecasts-and-resource-scheduling.md)) | `ForecastId` | `SM-CODE-FACTORY-FORECAST` | new |
| Round and intervention | the round store ([FR-087](./FR-087-flow-round.md)) | round number and intervention `id` | `SM-CODE-FACTORY-INTERVENTION` | kept as built: one intervention per round, judged by a later one; gains the lifecycle and its events; `flow-round/2` adds live stalls ([FR-092](./FR-092-stalls-and-interventions.md)) |
| Event | the factory log | `EventId` | none | new |

### Resources

A resource has a kind, a capacity, a source and a coverage. Coverage is `known` or `unknown`, and unknown never means unlimited.

| Kind | Capacity | Source |
|------|----------|--------|
| `lane` | slots of the lane | the roster |
| `host_units`, `host_memory` | units and bytes of a host | ix-build capacity samples |
| `reviewer` | reviewers of a role and model | the roster and review plans |
| `merge_slot` | one landing test at a time for each repository | the plan's landing groups |
| `token_budget` | tokens of a provider and model until a reset | the collector, when it observes the limit |

### Shared types

The ix-board library owns the types of every contract it reads or writes, in `factory::model`: newtypes for each identity above (never a bare `String`), closed enums for `Source`, `EventKind`, `Subject`, `TimeQuality`, `Resource` and `Hold`, and a `FactoryErrorCode` enum. A closed enum is matched exhaustively; an unknown value is an error, never mapped to a valid one. A payload type has `deny_unknown_fields`. Integer fields are converted with checked conversions. ix-display depends on these types and defines none of its own. ix-build, which is not a dependency of ix-board, publishes its own record types in its spec and ix-board parses them with the same rule: an unknown field or version is refused.

### Contracts

| Contract | Version | Writer | Reader | Rejects |
|----------|---------|--------|--------|---------|
| `factory-event` | 1, 2 | ix-board ingest, plan and factory commands. Typed handoff and operation forecast issuance records use version 2 only for a program that explicitly enabled the operation model. Legacy forecasts retain their version 1 events. | ix-board folds | unknown field, kind, format |
| `plan-show` | 1 | ix-board | agents | unknown field, format |
| `factory-replay` | 1 | ix-board `factory replay` (`factory::fold::ReplayReport`) | ix-board folds, `factory-view` ([FR-090](./FR-090-factory-read-models.md)) | unknown field, format |
| `factory-view` | 1, 2 | ix-board. The default publishes version 1. The operation model view explicitly requests version 2. | ix-display and version-aware ix-board consumers | unknown field, format |
| `forecast-issued` | 1, 2 | ix-board. Version 1 is the default. An explicit operation model forecast uses version 2 and a dedicated archive. | ix-board and version-aware display consumers | unknown field, format |
| `forecast-score` | 1 | ix-board | ix-board, ix-display | unknown field, format |
| `flow-round` | 2 | ix-board | ix-board, ix-display | unknown field, format |
| `build-event`, `build-record`, `host-capacity` | 1 | ix-build | ix-board ingest | unknown field, format |
| `token-record` | 2 | the collector | ix-board ingest | unknown field, format |
| `review-record` | 1 | `review post` | ix-board ingest | unknown field, format |
| `lifecycle` | 1 | kb | ix-board | unknown field, format |
| `flow-rule-pack` | 2 | kb | ix-board | unknown field, format |

Before opting a program into version 2 handoff journal writes with `plan handoff set --operation-model`, its operator upgrades the readers of that program's log. Views and forecast archives have independent read boundaries. An installed version 1 consumer continues to receive version 1 unless it explicitly requests the operation model. A version 2 reader can replay historical version 1 activities alongside typed records.

### Error codes

An error crossing a contract is a `FactoryErrorCode` (a `Copy` enum) in an envelope that carries the code, the source and a human sentence. No caller branches on the sentence. The codes:

| Code | Means |
|------|-------|
| `FE_FORMAT` | the `format` is not the one expected |
| `FE_UNKNOWN_FIELD` | a field the type does not name |
| `FE_UNKNOWN_KIND` | an event kind that is not declared |
| `FE_PAYLOAD` | the payload does not match its kind |
| `FE_TOO_LARGE` | a line over the limit |
| `FE_CONFLICT` | the same event id with another payload |
| `FE_SOURCE_UNREADABLE` | a source could not be read |
| `FE_NO_MOVE` | no declared move from the state for the event |
| `FE_GUARD` | the move's guard did not hold |
| `FE_STORE` | a store, the relay's program documents or its factory stream, could not be read or written |
| `FE_NO_ESTIMATE` | a figure is not given, with its reason in the envelope |

### What is kept, replaced and deleted

| Kept | Replaced | Deleted |
|------|----------|---------|
| The stored plan, its commands and intent (FR-075, FR-081); landing groups (FR-076); `plan next`'s withholding rules; `fleet assign` and its baseline; `logjam`; the ticket, batch and round reports; the build and token records | Plan `history` and stored states, by events (the plan's recorded state stays the plan's own and is compared with the fold); `plan project` and its backtest, by the forecasts of FR-091; `plan show`'s explanation, by the why-not-moving view; `flow round`'s accumulated waits are kept and live stalls are added | `flow history`, `flow watch`, their observation logs and the FR-078 and FR-074 requirements; the leave-one-out backtest of FR-083; the stored copies of any derived view |

### Applying this

A pack may declare no rule: the build and review packs are lifecycles with the events that move them.

Nothing here edits a lifecycle or a rule pack from ix-board. A new state, move, trigger, guard, timer or limit is added to the lifecycle or pack in the knowledge base, which is the owner.

## Acceptance Criteria

Named handoffs share types across plan, event log, replay and projections. A program owns the output identity, declaration revisions and typed uses. An operation has a stable member ticket or change subject and an exact lifecycle transition. A verified link relates a ticket, protected case or repository pull request with its immutable revision. An observation retains original provenance and distinct occurrence and recording times.

A declared delivery wave has a program-local identity, order, name, purpose, milestone and ordered ticket membership. Its stage may include several computed dependency levels. A reservation identifies its resource, operation, window and provenance. A confirmed exclusive environment reservation carries an authorized owner and booking reference.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-089-AC-1 | Every contract of the table is one Rust type with `deny_unknown_fields`; a value with an unknown field, another `format` or another version is refused with `FE_UNKNOWN_FIELD` or `FE_FORMAT` and no part of it is used. | Test |
| FR-089-AC-2 | Each identity is its own newtype; no contract field of an identity is a bare text or number, and a value of one identity does not convert to another without a named function. | Inspection |
| FR-089-AC-3 | A caller distinguishes errors by `FactoryErrorCode` only; no code path branches on the text of a message. | Inspection |
| FR-089-AC-4 | A closed enum is matched exhaustively, and a value the library does not know is `FE_UNKNOWN_KIND` or `FE_PAYLOAD`, never a valid wrong value. | Test |
| FR-089-AC-5 | A resource with unknown coverage is reported as unknown by every view and forecast that uses it, and is never taken as unlimited capacity. | Test |
| FR-089-AC-6 | ix-display and every other reader of a contract of ix-board use the library's type; a second struct with the same members exists nowhere. | Inspection |
| FR-089-AC-7 | ix-board holds no state name, move, guard, timer or limit: each is read from a lifecycle or a pack, and a command refuses a pack whose lifecycle is not the declared format. | Test |
| FR-089-AC-8 | No figure derived from the log is stored: deleting a cache leaves every view identical. | Test |
| FR-089-AC-9 | Typed output uses retain their member or change identity across rebatching. Named waves, evidence and resource reservations decode with their distinct identities; plan and log records written before these fields were introduced still decode. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the log.
- [FR-075](./FR-075-stored-plan.md), the plan and the packs.
