---
id: FR-071
title: Report which changes break a declared flow rule, from a rule pack
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-067"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-069"
    type: depends_on
provenance:
  source: SWM-1016
---
# FR-071: Report which changes break a declared flow rule, from a rule pack

## Description

`ix-board flow check --program <P>` SHALL observe facts about each change of a program and report, for every rule of a rule pack, whether the change keeps the rule, breaks it, or cannot be judged. `ix-board flow replay` SHALL run the same rules over the pack's recorded cases and compare each result with the one the case expects.

Rule names, titles, logic, the facts each rule reads and every limit SHALL come from the pack. ix-board observes facts and runs the pack with the `fsl` binary. A rule, threshold or lifecycle state is never defined in ix-board.

The pack runner SHALL work with any pack and any fact source. It knows no rule, fact or limit by name: a source supplies facts by name for each subject, and the runner gives each rule the facts it declares. `flow check` is one source, whose subjects are changes. A change is one pull request with the tickets it belongs to.

## Rule pack

A pack is a directory:

| File | Holds |
|------|-------|
| `pack.json` | Format `flow-rule-pack/2`; the FSL domain, the names of the model, rules and limits files, how a limit is given to a rule, and per rule its clause, title, object type, population, typed facts and optional limit name. A pack that lists no rule is a lifecycle and its triggers: it needs no model, rules, limits or cases. A pack with rules needs the model and rules files, and the limits file and limit fields when a rule names a limit |
| the model and rules files | The FSL source `fsl` reads |
| the limits file | `source` and `values`: whole numbers by limit name |
| `cases/*.json` | Format `flow-case/1`: the facts of one change at one moment and the expected result category per clause |

`pack.json` may also name a `lifecycle_file`, the exported lifecycle the rules guard. It must exist; the runner does not read it.

`pack.json` may have a `states` section: `first_match` lists entries of a `state` and the value each fact in `when` must have. The state of a subject is the first entry whose facts all match. It is unknown when a fact that was not read decides an entry before that match; a fact that was read and differs rules an entry out, whatever else is missing.

`states` may also name in `entered_as` the fact that says when a subject entered its state. Each entry then lists in `entered_from` the times the start is read from, and the start is the latest of those that happened. The runner gives the rules this fact in place of any the source supplies. It is null, no recorded start, for an entry without `entered_from`. It is missing with the reason when the state is unknown, when one of its times was not read and when none of them happened. An `entered_from` without `entered_as` is an error.

The object type of a rule with a limit refers to it in the field `limits`.

`pack.json` may have a `required_reviews` section: `methods` lists the review methods every change must have a record of for its head. When the section is present the list holds at least one method, each once and without blanks. `flow check`, [FR-067](./FR-067-review-merge-ready.md) and [FR-072](./FR-072-merge-gate.md) read it.

A fact is `boolean`, `integer` or `time`. A time is RFC 3339 text, or null when the event has not happened.

## Behavior

### Configuration

The pack directory is `--pack`, else `IX_BOARD_FLOW_PACK`, else `[flow] pack` of `~/.config/ix-board/config.toml`; without one a command that needs a pack is refused. The FSL binary is `--fsl`, else `IX_BOARD_FSL`, else `fsl` on `PATH`.

### One rule on one subject

The subject is given to `fsl run` as a `filament.state.snapshot/v1` holding one object with exactly the facts the rule lists. A time is whole seconds since 1970 UTC and a null time is 0. A fact that was not read is left out of the object. A rule with a limit gets the limit as one object, keyed by its name, that the subject's object refers to.

| `fsl` exit | Result |
|------------|--------|
| 0 | the rule holds |
| 10 | the rule is broken; the operands FSL compared are the witness |
| 20 or 22 | it cannot be told; FSL's cause is kept |

### Observed facts

A fact carries its value, its source and the time the source was read. A fact that a source does not give, or whose source could not be read, is missing with the reason. A missing fact is never replaced by a default.

| Fact | Source |
|------|--------|
| `observed_at` | The start of the check |
| `has_pull_request`, `draft`, `merged`, `merged_at` | GitHub pull request |
| `conflicting` | GitHub `mergeable`; missing while GitHub has not computed it. A merged pull request did not conflict. |
| `last_push_at` | The latest entry of GitHub's repository activity record that moved the head branch. Commit dates are not used. The record of a branch is read with a conditional request that carries the tag GitHub gave the last read, kept in a file between runs, so a branch that has not moved costs no request against the rate limit. A file that cannot be read or written is no error. |
| `closed` | At least one ticket of the change is completed, and every other one is completed, canceled or a duplicate. A change whose tickets were all canceled is not closed. |
| `closed_at` | When the last completed ticket was completed; null while `closed` is false |
| `cancelled` | Every ticket of the change is canceled or a duplicate |
| `cancelled_at` | When the last of them entered that status, as Linear records it; null while `cancelled` is false |
| `assigned` | True when a lane scope lists a ticket of the change. When none does, the stored plan (FR-075) gives it: true when a ticket of the change has a lane, false when none has. Missing when the plan does not hold the ticket: a lane may hold a whole project, and earlier scopes are not kept. |
| `ticket_ready` | Given by the stored plan (FR-075): true when every ticket of the change has been in a state the pack names by `ticket_ready`, false when one has not. Missing, with the reason, when the plan does not hold the ticket or the pack names no such state. |
| `blocked` | An open ticket of the change has a `blocked by` ticket outside the change that is not completed, canceled or a duplicate. Missing when no such ticket is known and the state of a blocking ticket was not read, as for an archived one. |
| `wait_ended_at` | The latest end, since the pull request was opened, of a wait of a ticket of the change: when a blocking ticket was completed or canceled. Null when no wait ended. Missing when a wait may have ended at a time that is not recorded: a blocking ticket that ended without a time or whose state was not read, or a resolved escalation. |
| `escalated` | The relay holds an unresolved escalation for a ticket of the change |
| `review_recorded` | A review record names the pull request and covers its current head under the coverage rule of FR-067, and every method the pack's `required_reviews` names has a record for that head as FR-067 defines it, on any ticket. While a required method has none, the fact's `detail` names it. |
| `findings_resolved` | A review is recorded and no finding of it is open under FR-067 |
| `review_rounds` | The number of distinct heads the review and disposition records name; a push adds none |
| `review_passed_at` | When the last record of a review with no open finding was posted; null while there is none |
| `review_requested_at` | The later of the time the pull request was marked ready (its creation if it never was a draft) and `last_push_at`, because a head cannot be frozen for review before it is pushed; null for a draft |
| `draft_at` | When it was last made a draft, else its creation; null when it is not a draft |
| `findings_recorded_at` | When the latest record of the reviews that have an open finding was posted; null while no finding of a review of the head is open |
| `findings_resolved_at` | When the latest disposition round of the reviews that had findings was posted; null while one is open, and when no review of the head had one |

A change's tickets are the ones FR-069 matches to its pull request, else the tickets labelled with the Block its title or branch names. A change without a ticket has no ticket facts.

Linear tickets come from the shared cache while it is within its configured age. A copy that is kept only because Linear could not be read is not a reading: the ticket facts are missing with the reason, and the source is listed as not read. Cancel times are not in that cache, so they are read from Linear for the canceled tickets the check needs, as a source of their own.

Review evidence is kept between runs in the workspace cache database and shared by every program and command that checks changes. A run asks the tracker only for the reviewer and lead records created or edited since the last run, for pull requests older than the kept evidence that were never looked up, and for tickets seen for the first time. Work elsewhere in the program (a pull request opened, pushed or merged, a ticket edited, a review posted) does not make it read the rest again.

Review records are found by the pull request their marker names, on any ticket. A review written as a comment without that marker is not a review record, so a change reviewed only that way has `review_recorded` false. `flow check` does not read assurance profiles, which would add a read at the head of every change, so methods that only a profile requires are not part of the fact. When a record of the pull request is incomplete, lost its SR identifier or binds to no review, or when the coverage of the head or of a required method depends on a `final-fix` record whose diff was not measured, the review facts are missing.

### Changes observed

Every open pull request of the program's repositories, and every one merged within `--merged-within` (default `24h`).

### Readings

A check writes no log. A reading of a change, as `factory view --section readings` gives it, is one JSON object of format `flow-observation/1`: `at`, the pack's `lifecycle`, the `item`, its `state`, its observed `facts` as a case file holds them, and in `findings` each rule that did not hold with `result` `violation` or `refusal` and, for a refusal, the `missing` fact. `state` is the one the pack names, or null when it is unknown or the pack has no `states`. A reading whose state is null says why in `state_reason`: the unread facts that decide it, with the reason each is missing, or that the pack names no state for the facts.

[FR-088](./FR-088-factory-event-log.md) keeps the events these readings are derived from; the readings of the past and of a change that moves are a replay of it (`factory view --section readings`), and no second log of readings is written.

### Exit status

| Exit | `flow replay` | `flow check` |
|------|---------------|--------------|
| 0 | every result matched | every rule holds on every change and every source was read |
| 1 | a result did not match | a rule is broken or cannot be told, or a source was not read |
| 3 | the pack, a case, the program or the `fsl` binary is missing or invalid | the same |
| 4 | an `fsl` run failed | an `fsl` run failed, no repository could be read |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-071-AC-1 | The pack directory and the `fsl` binary are the flag, then the environment; the binary then defaults to `fsl` on `PATH`. No named pack, a missing or malformed pack file, an unknown field or format, a rule naming an unknown limit, a `required_reviews` list that is empty, repeats a method or holds a blank one, and a missing `fsl` binary are each an error naming the file or binary, with exit 3 and no result. | Test |
| FR-071-AC-2 | The snapshot object holds exactly the rule's facts that were observed: a boolean, an integer, a time as whole seconds, a null time as 0, and no member for a missing fact. A rule with a limit gets the pack's amount and a reference to it. | Test |
| FR-071-AC-3 | Exit 0 is holds, 10 is broken with FSL's operands, 20 and 22 are cannot tell with FSL's cause and the missing member. Any other exit, or an outcome that contradicts the exit, is an error and never a result. | Test |
| FR-071-AC-4 | `flow replay` runs every case against every clause it expects a result for, prints expected against actual with totals, and exits 1 on any mismatch. A pack without cases, a case naming an unknown clause, fact or category, and a value that does not fit its fact type are errors. | Test |
| FR-071-AC-5 | For each fact the check reports the value, source and read time given in the observed facts table. The last push comes from the activity record and ignores branch deletion; a branch whose record has not changed is read with its kept tag and its kept answer is used. | Test |
| FR-071-AC-6 | Review facts follow the coverage and finding rules of FR-067 for the current head: a record of an older head does not count as recorded, and an ambiguous record leaves the review facts missing. | Test |
| FR-071-AC-7 | A fact whose source was not read, and a fact the pack names that the source does not supply or supplies with another type, is missing with the reason. A rule that reads it is reported as cannot tell with that reason, and is never counted as holding. | Test |
| FR-071-AC-8 | `flow check` lists each broken rule with the change, the rule's title, its limit, the witness and the facts used, and lists separately each rule it could not tell and why. Results are ordered by change and then pack order, so the same facts give the same output. | Test |
| FR-071-AC-9 | An unreadable repository or source is listed as unavailable while the others are still checked. Tickets from an expired cache after a failed or refused read count as unreadable. When no repository can be read the command fails with exit 4. | Test |
| FR-071-AC-10 | The same evaluation runs for any pack and for facts from a source other than pull requests, given by name. | Test |
| FR-071-AC-12 | The state of each subject is the first entry of the pack's `states` whose facts all match, and is null when an unread fact decides an earlier entry, when no entry matches and when the pack has no `states`. A reading with a null state gives the reason in `state_reason`. | Test |
| FR-071-AC-13 | The fact `entered_as` names is the latest time in `entered_from` of the entry that names the state, whatever the source supplies under that name. It is null for an entry without `entered_from`, and missing with the reason when the state or one of those times is unknown. | Test |
| FR-071-AC-14 | With `required_reviews` in the pack, `review_recorded` is true only when every required method has a record for the current head; otherwise it is false, its `detail` names each method without one, and the text report prints that detail with the finding. Without the section the facts are those of FR-071-AC-6. | Test |
| FR-071-AC-15 | A check or plan controller run re-reads no review record it already holds: with nothing new it makes one tracker request for review evidence, whatever the number of pull requests, and a pull request opened, pushed, merged or reordered, or a review posted, since the last run adds at most the requests for that pull request's own tickets. A record created or edited since the last run is in the next run's facts, also when another host wrote it. A kept record in use that was last confirmed over an hour ago is confirmed at the tracker again, oldest first, in at most four requests a run, and a deleted one is dropped. A read that was interrupted resumes at the page where it stopped, or starts again after six hours or when the tracker refuses that place. A run that finishes an earlier run's read of updates then reads what changed since that read began, before it answers. Evidence that no run used for seven days is dropped and read again when it is wanted. A tracker failure leaves the review facts missing. | Test |
| FR-071-AC-16 | The cancel time of a ticket is read from the tracker once for each update time the workspace snapshot gives for the ticket. | Test |
| FR-071-AC-17 | A read of updates begins at the time the tracker gives with its first answer (the `Date` header), and the next read asks for what was updated since ten minutes before that time. The clock of the host does not take part: one that runs hours ahead or behind, or is corrected between runs, hides no record, also when the kept evidence is first created. When the tracker gives no time for the first answer of a read, the review facts are deferred. A burst of updates larger than one run can read is read by later runs and then not again. | Test |

## Dependencies

- [FR-019](./FR-019-program-scope-check.md), the program document and its repositories.
- [FR-055](./FR-055-one-scope.md), the lane scopes.
- [FR-067](./FR-067-review-merge-ready.md), the coverage and open-finding rules.
- [FR-069](./FR-069-blocks.md), pull-request attribution.
- The `fsl` binary, version 0.3.1 or later.
