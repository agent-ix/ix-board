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

`ix-board factory` SHALL keep, for each program, one append-only log of typed events as one stream in the relay (the Redis bus that holds the program document), that holds every fact about the program's work that a read model needs: what the plan says, what the code host, tracker, review records, build service, token collector and lanes did, and what the factory itself issued (forecasts, interventions). A read model ([FR-090](./FR-090-factory-read-models.md)) is a pure fold of the log. Nothing a read model derives is stored, apart from a cache that can be deleted without loss.

Each source keeps its own durable record, and the log is the normalised union of them: ix-build its `builds.jsonl`, the collector its token records, the tracker its review comments, the code host its pull requests. The log copies no source's record. It holds an event naming the source record by its id. The plan and the factory's own commands are not read from anywhere: they append their events to the log themselves, and the plan keeps its intent (items, order, waits, groups) and no history. What needs a past move of the plan (`plan next`'s withholding rule of [FR-075](./FR-075-stored-plan.md), the shared `eligibility` of [FR-090](./FR-090-factory-read-models.md), and the ticket stays of `flow batch-report`) reads the plan events from this log.

`ix-board flow history` (the former FR-078) and `flow watch` (the former FR-074) are replaced by `factory ingest`. Their separate observation logs are deleted: a past state is a replay of events whose times the sources recorded, not a second derivation.

## Behavior

### The event

An event is one JSON object on one line, at most 64 KiB:

| Field | Type | Meaning |
|-------|------|---------|
| `format` | text | `factory-event/2` for typed handoffs and operation forecast issuance, `factory-event/1` for all other event kinds |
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
| `plan` | `item_added`, `moved` (operation, `from`, `to`, guard not checked), `assigned`, `order_set`, `waits_set`, `radius_set`, `verify_set`, `dispatch_recorded` (batch, lane and `stage` of `spec` or `code`, with `code` the legacy default), `handoff_recorded` (program-scoped editor, revision and typed before and after records), `record_taken_back` (`fleet assign` took back the record of an assignment that was refused), `reconciled`, `hold_set`, `hold_released` |
| `repo` | `pull_opened`, `draft_changed`, `pushed` (head), `pull_merged`, `pull_closed`, `conflict_changed`, `checks_changed` |
| `tracker` | `ticket_state_changed`, `blocker_added`, `blocker_removed`, `ticket_closed` |
| `review` | `review_requested`, `review_recorded` (pull request, head, method, verdict, findings), `disposition_recorded` |
| `build` | `queued`, `admitted`, `started`, `ended` (outcome, failure code), `capacity_sampled` ([ix-build FR-023, FR-024](https://github.com/agent-ix/ix-build)) |
| `token` | `usage_recorded` (series, role, model, counts) |
| `lane` | `assigned`, `turn_ended`, `went_quiet` |
| `controller` | `merge_observed`, `close_observed` |
| `factory` | `forecast_issued`, `operation_forecast_issued` (version 2), `forecast_voided`, `intervention_applied`, `intervention_outcome` (verdict), `round_recorded` |
| `log` | `source_gap`, `source_resumed`, `source_conflict`, `repo_disposition` |

### Ingest

`ix-board factory ingest --program <P> [--source <name>]… [--since <duration>]` reads each named source (all configured ones by default: `repo`, `tracker`, `review`, `build`, `token`, `lane`, `controller`) from where it lives, turns each new fact into an event, and appends it. It is the only writer of events a source made. Two other writers append to the same log, each only its own source: the plan's commands append `plan` events (`item_added`, `moved`, `assigned`, ...) as they change the plan, and `plan project` and `flow round --record` append `factory` events (`forecast_issued`, `intervention_applied`, `intervention_outcome`, `round_recorded`). A plan command that makes a `moved` event whose operation the pack marks `cancels: true` (`plan move`, `reconcile`, or `advance`) also appends a `forecast_voided` event for each open forecast naming the item, in the same step. Ingest has no `plan` or `factory` adapter and reads no plan history, so a plan event has one writer and the plan holds no history for ingest to read.

**Where the log is.** The log of a program is one append-only stream in the relay, named by the program: a list of event lines and, beside it, the first payload seen under each event `id`. Every host appends to it and reads it directly through the relay, as it does the program document: no host owns it, nothing is forwarded to an owner, and no path, file or program-document field names it. The relay appends an event only when its `id` is not yet in the stream, and answers each event `new`, `duplicate` (same payload) or `conflict` (another payload, which stays out; the answer counts the conflicts of the id), so two hosts that read one fact give one event. A plan command, `fleet assign` and ingest therefore run the same on any host. The relay does the append in one Redis transaction (WATCH and MULTI/EXEC) with the program document's own compare-and-set, so it needs no change in ix-relay.

**Each host ingests its own records.** A source that lives on one host (that host's `builds.jsonl`, its token records, its lanes) is ingested by `factory ingest` run on that host, which appends its facts with that `host`. A shared source (`repo`, `tracker`, `review`, `controller`) may be ingested from any host. No host reads another host's files and none is forwarded to.

**Write order.** A plan command computes its events and the new program document, and the relay applies them in one atomic step: it checks the revision (the one the command read, or the one `--revision` names) and that no event `id` of the step is in the stream, writes the program document and appends the events, or does none of it. A refused command (a revision conflict, a limit, a move the lifecycle does not declare) appends nothing and writes nothing; one that met a concurrent write without `--revision` reads the program again, repeats its checks and tries again, so a retry never meets stale events. The same step carries every other write of a program document (`fleet assign` recording, linking and taking back an assignment, program and scope edits, automation grants, program create): a write with no events is the document write with an empty list. The plan has no list of applied commands and the fold has no events above the document's revision: a plan event is in the log exactly when the plan took the change, also when the relay's reply was lost, and the next command is not blocked. A plan event's id is `plan:<program>:<revision>:<sequence>`, with the revision the write produces, so it is unique because the atomic step creates that revision once. `program delete` takes the program's stream out with its document; a stream left behind refuses the first write of a program made again with `FE_CONFLICT` and leaves the plan as it was. An event of the step over 64 KiB (`FE_TOO_LARGE`), with a time that cannot be written as RFC 3339 (`FE_PAYLOAD`) or with an `id` the stream holds (`FE_CONFLICT`) refuses the whole step, with exit 4: none of its events is kept and the program document is unchanged.

**Size and retention.** An event is at most 64 KiB, and typically under 1 KiB. The stream is not part of the program document and is not bounded by it. It is never trimmed automatically: no maximum length, no expiry, no compaction. The only way an event leaves the log is the deletion of its program.

**Reading the log.** `factory log --program <P> [--source <name>]…` prints the events, one JSON object per line, in the order they were appended, only those of the named sources when `--source` is given. `factory replay` prints the replay of [FR-089](./FR-089-factory-model-and-contracts.md)'s `factory-replay` contract. Its rule packs are named by `--change-pack`, `--batch-pack`, `--landing-pack` and by the variables `IX_BOARD_FACTORY_BUILD_PACK`, `IX_BOARD_FACTORY_REVIEW_PACK`, `IX_BOARD_FACTORY_FORECAST_PACK` and `IX_BOARD_FACTORY_INTERVENTION_PACK` (the lifecycles of a build, a review, a forecast and an intervention). A pack in which two operations from one state can match one event, or in which an operation with triggers leads to several targets and does not return to the state before a wait (`returns_to_previous`), is refused when it is read, with exit 3. A program with no document has no log: its commands exit 3.

**When the relay is down.** `factory ingest`, `factory log`, `factory replay`, `plan next` and `plan show` read or write the relay, so with it down each changes nothing, gives no partial figure and exits 4 (`FE_STORE`); a plan command exits 4 too, since the program document is in the same relay. The sources keep their own records, and the next ingest (with `--since` for what it missed) appends them. A source that is read but whose append the relay refuses is not counted as read.


A source's facts are read by an adapter that ix-board owns and that defines no state of its own. `--since` makes an adapter read a source's history as well as its new facts. A fact the source gives a time for is appended with that time and `exact`, so a rebuilt past is not a guess.
A stamped `reviewer` marker with a valid repository, SR id and run, and the exact fields `method=design-note pr=none head=none`, participates in the existing SR ownership and numbering rules. It supplies no pull-request review or disposition evidence. The adapter emits neither a fact nor a refusal for this design note.

The `id` is `<source>:<source_id>`. A source that gives its records an id (a build's `event_id`, a token record's `series`, `born` and end, a review's record id) gives it. For one that does not, the adapter forms it from the subject, the kind and the fact's own discriminator, so that two different facts differ and one fact read twice does not: `repo:<repository>#<number>:pushed:<head>`, `repo:<repository>#<number>:draft_changed:<draft>:<updated_at>`, `repo:<repository>#<number>:checks_changed:<head>:<state>:<completed_at>`, `repo:<repository>#<number>:pull_merged:<merge_commit>`, `tracker:<ticket>:ticket_state_changed:<state>:<at>`, `tracker:<ticket>:blocker_added:<blocker>:<at>`, `plan:<program>:<revision>:<sequence>` for a plan command (the revision its write produces), and for the factory's own events `factory:<forecast_id>:issued`, `factory:<forecast_id>:voided:<item>`, `factory:<intervention_id>:applied`, `factory:<intervention_id>:outcome:<round>` (the round that judged it, so a `not_yet_measurable` judged again by a later round is a new event) and `factory:<round_id>:round_recorded`. A change of the same record is a new fact, so it has a new `id`, and is not a `source_conflict`.

A fact whose `id` is in the log with the same payload is dropped and counted as a duplicate. The same `id` with another payload is not appended over the first: a `source_conflict` event names both, the first stays, and the reading is reported. An unread source other than Repo gives one `source_gap` event (source, since when, code) and one `source_resumed` on recovery.

**Partial Repo reads.** Admit independently verified observations alongside one gap per original unresolved Repo cut. Retry the controller’s fixed interval without opening it twice. Keep each newly unproved interval separate. Report Repo unread and name the missing scope, interval and facets, marking unknown coordinates explicitly. Preserve the original fact IDs, event times and time quality, including backfill and late observations. A successful read of a smaller scope cannot recover the program-wide Repo source. The controller applies the [GitHub coverage profile](../machines/M54-incremental-source-cursor.md#github-repo-coverage) and [journal recovery rules](../machines/M55-event-ingestion-and-replay.md#partial-repo-batches) before emitting a resume. Existing valid gap and resume events retain their replay semantics.

Publish one program-wide Repo `source_resumed` marker in replay order after all open gaps. Atomically recheck the scope revision, cut, stream, checkpoint and every open gap including concurrent additions. Each scoped gap requires authenticated recovery and complete dispositions for its own original interval. On contention reread and revalidate. An unscoped legacy gap blocks current coverage unless the prospective rule below is satisfied. The aggregate marker confers no scoped recovery authority.

Only for a legacy Repo gap lacking both original scope and repair receipt, an authorized operator may record a prospective disposition in the protected owner record. Bind the exact original marker ID and program incarnation to the authenticated actor, action time and nonempty reason. Verify the original authority and durable record on replay. No automatic action, inferred scope, CLI assertion or unknown evidence qualifies. Never edit, retire or resume the original marker. Its historical interval remains incomplete forever.

The disposition grants no freshness. Require a new independently sealed M54 cut begun and observed strictly after the disposition, with M55 admission and owner checks. Atomically compare every exact disposition, its referenced marker, the new cut and all concurrent gaps under the publication gate above. Project current freshness only from the new proven coverage boundary. Retain that boundary and the disposition references for replay. Any missing, stale or ambiguous input withholds freshness. Historical queries overlapping the unproved interval always report incomplete.

Record one append-only `log.repo_disposition` per legacy marker and program incarnation. Record the protected grant reference with the action. An exact retry returns the original record. A conflicting retry is refused. Ordinary ingestion must refuse this kind and any attempt to publish Repo recovery. Carry prospective evidence only on the single aggregate Repo `source_resumed` as an optional section with the exact disposition IDs, incarnation, new cut identity, start, observed coverage bound and seal reference. Omit it on older records. Preserve all scoped receipt references. Apply the boundary only when publication is visible at both the event and knowledge cuts.

### Replay

Events are folded in the order of `event_time`, then `observed_time`, then `id`. An event with a null time is folded after those with a time of the same subject, is used for state, and is used for no duration. Replay up to a time `T` (`--at`) takes the events whose `event_time` is not after `T` and whose `observed_time` is not after the cut-off (`--known-at`, default now), so what was known then can be told from what is known now.

The same log gives the same output, byte for byte.

A **late event** is one whose `event_time` is before an event of the same subject that is already in the log. It is appended and changes the replay. A fold names the late events that changed a result, with the delay.

A **missing event** is a gap. A stay that overlaps a `source_gap` of a source that could end it is `incomplete`, and an incomplete stay is left out of every duration sample ([FR-091](./FR-091-forecasts-and-resource-scheduling.md)).

### Moves from events

The fold makes the moves the declared lifecycles allow ([FR-075](./FR-075-stored-plan.md)). A lifecycle move names its operation and guard ([FR-075](./FR-075-stored-plan.md)); the rule pack of the lifecycle names, for each operation, the triggers that make it (`on`) and the derived facts that must hold (`when`), in `flow-rule-pack/2` of the knowledge base; no `on` means only a command or a person makes it. A trigger is `<source>.<kind>`, which matches every event of that kind, or `{event, payload}`, which matches an event of that kind whose payload fields equal the values named (a list means any of them). Operations from one state that share an event kind are told apart by the payload or by `when`, so one event matches one operation; a pack in which two operations from one state can match one event is refused when it is read, with exit 3. `when` is an object of derived facts that must hold. `returns_to_previous: true` on an operation (the change's `unblock`, the batch's `release`) makes its target the one of its declared targets that is the state the item held before the wait (`resumes_to`); an operation that has an `on` and several targets and no `returns_to_previous` is refused with the pack (exit 3): a payload or a `when` selects an operation, never a target. An operation with no `on` may have several targets: only a command makes it, and `plan move --to <state>` names the target, which must be one the lifecycle declares.

The payload fields a trigger names:

| Event | Field | Values |
|-------|-------|--------|
| `build.ended` | `outcome` | `succeeded`, `failed`, `timed_out`, `cancelled` |
| `build.ended` | `ran` | true when the request had started |
| `review.review_recorded` | `verdict` | `clean`, `findings` |
| `repo.draft_changed` | `draft` | true or false |
| `plan.moved` | `operation`, `final`, `origin` | the plan operation made; true when the state reached has no move out; `command` or `advance` |
| `plan.dispatch_recorded` | `stage` | `spec`, `code` |
| `factory.intervention_outcome` | `verdict` | `helped`, `did_not`, `not_yet_measurable` ([FR-087](./FR-087-flow-round.md)) |

**Routing.** An event reaches the lifecycle subject that owns it by one rule for each subject kind. The fold computes the route from the plan and the event's own fields; nothing else.

| Event subject | Reaches | Found by |
|---------------|---------|----------|
| `pull_request` | the change | the ticket the pull request names ([FR-084](./FR-084-flow-ticket-report.md)) |
| `pull_request` | the batch and the landing group | the change's batch in the plan, and the batch's group |
| `build` | the batches, groups and changes it served | the `subjects` of the build's events; a ticket subject is matched when the `head` it names is the head the fold holds for that change now; a batch or group subject is matched by its member tickets (see `tested_head`); a landing group also requires its own subject's `base` and the group's recorded base to be present and equal |
| `review` | the change, and its batch | the ticket of the review's pull request |
| `forecast` | the forecast | its id; `plan.moved` and `repo.pull_merged` reach every open forecast whose items include the moved or merged item |
| `intervention` | the intervention | its id |
| `change`, `batch`, `landing_group` | itself | the plan |

An event that reaches no subject is recorded with `FE_NO_MOVE` and the reason `no subject`.

**Derived facts.** The fold computes these from the log and the plan, and a pack's `when` and rules read them: `members`, `members_done`, `all_members_merged` (every pull request of the batch or group is merged), `all_items_ended` (every item of a forecast has reached a final state), `tested_head` (of a change: a `build.ended` with `outcome` `succeeded` whose subject `head` for the ticket is the head the change holds now; of a batch or landing group: a succeeded build that names every member ticket at the head each member change holds now, and a build that leaves one out or names it at another head covers nothing; a landing group also requires the base match above), `review_recorded` and `findings_resolved` (of a change: a `review_recorded` at the head now; of a batch or group: one for every member change at the head it holds now), and the other facts the packs' rules name. A `pushed` event at a head other than the one a test or review covers clears the fact.

**Plan moves.** A `plan.moved` event with `origin` `command` is the plan's own command making the move named in `operation`, and the fold applies that operation when the lifecycle allows it. A `plan.moved` with `origin` `advance` was made by `factory advance` to follow a move the fold had already made; it is kept for the record and triggers no move, so a move the fold makes never causes another through `advance`.

For an event, the fold finds the moves of the routed subject's lifecycle from its state whose trigger matches the event and whose `when` holds on the derived facts as they are after it, and its guard holds. No such move leaves the state as it is and records why: no move from the state, or the guard that did not hold.

A fact seen after the state it follows is a **late discovery**. The pack declares it in `late_discovery`: the operation, the states it may be made from, the state it leads to, the events that show it and a `when` that must hold. For a batch and a landing group `when` is `all_members_merged`, so one merged pull request of five makes no move. It is outside the proven path of the lifecycle: it records an outcome and does not decide one, and a rule broken by the state it reaches (a merge without a review) is a finding. The fold makes that one move when no declared move of the lifecycle applies, marks it `observed_after`, and makes no intermediate move. A pack that declares none leaves the item where it is, and the read model shows the disagreement ([FR-090](./FR-090-factory-read-models.md)).

An approval is never inferred. A review, a pass of a test or a merge is a move only when its own event is in the log at the head it names (a build's `head` comes from the request's `--head`, [ix-build FR-025](https://github.com/agent-ix/ix-build); a build with no `head` for a subject covers no head and passes no test); a `pushed` event at another head clears the test and the review facts, as the pack's operations say.

### Writing back

The fold only reads. `ix-board factory advance --program <P>` makes the plan's recorded state follow the fold by making through the plan's own commands the moves the fold made and the plan lacks (each recorded as a `plan.moved` with `origin` `advance`), and only while the program's `[factory] advance` is set. It is off by default. It sends no assignment, writes to no tracker and starts no build. A replay in which a case of the lifecycle's pack fails keeps it off: `advance` refuses and names the case.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | done |
| 1 | done, and a source was not read |
| 2 | refused: `advance` is off or a replay case fails |
| 3 | an unknown program, source, pack or lifecycle |
| 4 | the relay's stream or a source file cannot be read or written (a plan command then changes nothing), or an event was refused |

## Acceptance Criteria

Write typed declarations, accepted observations, withdrawals and replacements to the existing atomic plan journal. Older named handoff activity entries restore the same model. Apply provider observations at the operation's actual cut and report divergence when the governing operation remains held.

The forecast issuance kind names the archive contract for that record. Both issuance kinds supply the same lifecycle observation.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-088-AC-1 | An event with an unknown field, an unknown kind, a payload of another kind or another `format` is refused with its stable code and line, and nothing of that line is appended. | Test |
| FR-088-AC-2 | A fact ingested twice, also from two hosts or two runs, gives one event; the same `id` with another payload gives a `source_conflict` event and leaves the first. | Test |
| FR-088-AC-3 | `event_time` and `observed_time` are both kept; `observed_time` is set by the log, and a source cannot set it. | Test |
| FR-088-AC-4 | The same log gives the same replay bytes; `--at` and `--known-at` give the state at that time as known at that time. | Test |
| FR-088-AC-5 | A late event is appended, changes the replay, and is listed with its delay. | Test |
| FR-088-AC-6 | Each unresolved Repo cut gives one `source_gap`. Only complete recovery of all scoped Repo cuts and satisfaction of AC-32 for each unscoped legacy gap gives one program-wide `source_resumed`. Other sources give one gap per interruption and one resume on recovery. A stay that overlaps the gap is `incomplete` and counted in no duration. | Test |
| FR-088-AC-7 | A move is made only when a move of the lifecycle from the state names the event's kind and its guard holds; otherwise the state stays and the reason is listed. | Test |
| FR-088-AC-8 | A merge seen while the change is Planned makes the one `late_discovery` move the pack declares, marked `observed_after`, with no intermediate move and no approval; with no such declaration the item stays and the disagreement is listed. | Test |
| FR-088-AC-9 | A push at another head clears the tested and reviewed facts of the change and the batch before any later merge move is judged. | Test |
| FR-088-AC-10 | An event with a null `event_time` is used for state and for no duration. | Test |
| FR-088-AC-11 | `ingest --since` writes the facts a source dates with their own times and `exact`, and rebuilds the same events a live ingest would have written. | Test |
| FR-088-AC-12 | `advance` makes only moves the fold made, through the plan's commands; it sends no assignment, writes to no tracker, starts no build; it is refused while it is off or a replay case fails. | Test |
| FR-088-AC-13 | Two concurrent writers (ingests, or an ingest and a plan command) append each event once and leave the log with whole lines. | Test |
| FR-088-AC-14 | A `build.ended` for a running build makes the one move its `outcome` and `ran` name (success, failure, timeout, abandon or cancel); a `review_recorded` makes the one move its `verdict` names; an `intervention_outcome` the one its `verdict` names; no event matches two operations of one state. | Test |
| FR-088-AC-15 | A `pull_merged` of a pull request reaches its change, its batch and its landing group; a `build.ended` reaches each subject it names; an event that reaches no subject is recorded with its reason. | Test |
| FR-088-AC-16 | One merged pull request of a batch or group of two makes no move and no late discovery; the second makes the move. | Test |
| FR-088-AC-17 | A succeeded build whose subject `head` is not the head now, or has none, passes no test; a later push at another head clears a pass. | Test |
| FR-088-AC-18 | A `plan.moved` with `origin` `advance` triggers no move; `advance` run twice makes the plan's moves once. | Test |
| FR-088-AC-19 | Two facts of one record that differ (a draft changed twice, checks that changed) get two ids and give no `source_conflict`; one fact read twice gives one. | Test |
| FR-088-AC-20 | A plan command writes the program document and its events in one atomic step: a refused command (revision conflict, limit, undeclared move, an event over the size limit, an event time that cannot be written, an event id already in the stream) leaves both unchanged, and a retry appends its events once, naming the revision it reached; a step the relay committed but did not acknowledge leaves the document and its events together, so the next command is not blocked; `fleet assign` appends `assigned`, `dispatch_recorded`, `item_added` and `record_taken_back` events by the same step. | Test |
| FR-088-AC-21 | `forecast_voided` is appended, once for each open forecast naming the item, by any plan command (`plan move`, `reconcile`, `advance`) that makes a `moved` event whose operation the pack marks `cancels: true`; a `not_yet_measurable` judged again by a later round gives a new `intervention_outcome` id; a pack with two operations from one state matching one event is refused with exit 3, and so is one whose operation has an `on`, several targets and no `returns_to_previous`; an operation with no `on` and several targets is accepted and `plan move --to` picks a declared target. | Test |
| FR-088-AC-22 | Two hosts append to one program's stream directly: a plan command, `fleet assign` and ingest run on either land in the one stream, with no host named in the program document and no forwarding; two hosts that read one shared fact give one event. | Test |
| FR-088-AC-23 | Each host ingests its own local records (builds, tokens, lanes) with its `host`; the stream is never trimmed automatically; `factory log` prints its events, one per line, only those of the sources named by `--source`. | Test |
| FR-088-AC-24 | With the relay down, ingest, `factory log`, `factory replay`, `plan next`, `plan show` and every plan command exit 4 with `FE_STORE` and change or show nothing partial; ingest appends nothing and the next ingest appends what it missed. | Test |
| FR-088-AC-25 | Replay evaluates typed handoffs at the revision and observation cut for each operation, including late discovery. A reported effect whose mandatory handoff is unmet is visible as a disagreement and never advances plan state. A later replacement or withdrawal does not change the decision at an earlier cut. | Test |
| FR-088-AC-26 | Typed handoff journal records and their legacy equivalents replay to the same declarations and evidence at a common cut. A premature provider effect is retained as an observation with the exact withheld move. | Test |
| FR-088-AC-27 | With a valid design note, a pull-request review and a malformed review marker in one source, ingest emits the dated pull-request review and reports the malformed marker. The design note adds no event, refusal, or source gap. | Test |
| FR-088-AC-28 | Exhaust the shared GitHub deadline after a verified pull. Keep its facts once at their original IDs and dates alongside a named Repo gap. No read gets a fresh deadline. | Test |
| FR-088-AC-29 | Moving pages, a closed unmerged pull, and late status or push data at unchanged PR update time cannot be skipped by continuation. Retain verified facts and keep unproved facets open across wakes. | Test |
| FR-088-AC-30 | After a lost reply, verify every admitted record at its exact position and canonical bytes. Short, mismatched or uncertain readback advances no checkpoint. Replaying a conflict preserves its original disposition and adds no copy. | Test |
| FR-088-AC-31 | Restart and competing writers cannot advance past a missing original owner disposition or reuse a stale cut. Emit exactly one Repo resume after proving every original scoped gap across repositories, including gaps added during repair, subject to AC-32. | Test |
| FR-088-AC-32 | An authorized recorded disposition naming one unscoped legacy Repo marker, actor, time and reason permits prospective freshness only from a new sealed post-action cut after atomic M54/M55 verification. Refuse missing authority, wrong marker, prior or simultaneous cuts, concurrent unproved gaps and substitution for scoped repair. Replay preserves the marker and permanent historical incompleteness. | Test |

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the plan and its commands.
- [FR-071](./FR-071-flow-check.md), the rule packs and the evaluator the guards run on.
- [FR-089](./FR-089-factory-model-and-contracts.md), the shared types and error codes.
