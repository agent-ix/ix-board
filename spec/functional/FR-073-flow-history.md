---
id: FR-073
title: Rebuild the past states of a program's changes as an observation log
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-067"
    type: depends_on
provenance:
  source: SWM-1034
---
# FR-073: Rebuild the past states of a program's changes as an observation log

## Description

`ix-board flow history --program <P> --pack <DIR> --since <duration> --log <FILE>` SHALL write a new observation log (FR-071, format `flow-observation/1`) of the states a program's changes had in the past, rebuilt from the times in the records that `flow check` reads.

A past reading is what `flow check` would have written at that moment. ix-board sets every record back to the moment and then derives the facts, the state and the start of the state with the code of `flow check`. There is no second derivation.

A fact that no record places in time is missing with the reason. A state is written only when the facts of the moment decide it. Otherwise the line has a null `state` and says why in `state_reason`.

## Behavior

### Changes

The changes are the ones FR-071 observes with a merge window of `--since`: every open pull request of the program's repositories and every one merged since then. A pull request that was closed without a merge is not read, by `flow check` or here.

### Setting the records back

At a moment, a record exists when its own time is not later than the moment.

| Record | At a moment |
|--------|-------------|
| Pull request | Exists from its creation. Merged from its merge time. |
| Draft state | What the last draft event up to then set; before the first event the opposite of what that event set. Missing before the earliest event read when GitHub has earlier ones. |
| Pushes | The entries of the repository activity record up to then. Missing before the earliest entry read. |
| Head | The commit the last of those pushes left; after the last push of all, and after the merge, the pull request's head. Without it the review facts are missing. |
| Conflicts | Missing while the pull request is open: GitHub keeps no record of past conflicts |
| Review records | The comments posted up to then, read again as FR-067 reads them |
| Tickets | The state the ticket's Linear history gives for then. A ticket does not exist before its creation. |
| Blocked-by relations | Those created up to then |
| Escalations | Not there before they were filed. From then on open while the relay holds one unresolved. `escalated` is missing after the filing of one that is resolved now, because the relay does not record when it was resolved. |
| Lane scopes | Missing: earlier scopes are not kept |

The title and branch of a pull request, and so the tickets it is matched to, are the present ones. So are the pack's states, rules, limits and required review methods. A record that was deleted since, such as a removed relation, leaves no trace.

### Reading times

A change is read at each moment in the window at which one of its records begins: its creation, a draft event, a push, the merge, a review record, a state change of one of its tickets or of a ticket that blocks one, a blocked-by relation, and the filing of an escalation. A change that was open when the window starts is also read at the window's start, so a replay begins with the state it had. A reading whose facts are those of the reading before it, apart from the time, is not written.

`at` is the moment, and the fact `observed_at` has the same value.

### Findings

Every rule is run on the facts of the moment. `findings` lists the rules those facts break. A rule that the facts of the moment cannot decide is not listed: that a past fact was not recorded says nothing about the change. A limit that ran out between two readings shows at the next reading that still breaks it, and nowhere if there is none.

### Output

Lines are ordered by time, then by repository and pull request number. The same records and window give the same bytes.

The log is a new file. When it exists the command stops before it reads any source, so history is never written after later readings. A log that `flow history` wrote can then be given to `flow check --log` and `flow watch`, which append to it.

The command reports the window, the number of changes and lines, the number of lines per state, the number of null states per reason, and each source that was not read. The JSON report has format `flow-history/1`.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | the log was written and every source was read |
| 1 | the log was written and a source was not read |
| 3 | the pack, the program or the `fsl` binary is missing or invalid; no log |
| 4 | an `fsl` run failed, no repository could be read, or the log exists or could not be written |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-073-AC-1 | A change whose records carry known times gives one reading at each moment its facts changed, in time order, with the state `flow check` derives from the facts of that moment. | Test |
| FR-073-AC-2 | A fact whose value at a moment no record gives is missing with the reason. When such a fact decides the state, the line has a null `state` and a `state_reason` that names the fact and the reason. | Test |
| FR-073-AC-3 | The head at a moment is the commit the last push up to then left, and review facts are those of the review comments up to then for that head. | Test |
| FR-073-AC-4 | The state of a ticket at a moment comes from its Linear history, also for a ticket that was completed, reopened and completed again. A blocked-by relation counts from its creation. A ticket whose history needs more than one page is read to the end. | Test |
| FR-073-AC-5 | `findings` of a past line lists each rule the facts of the moment break and no rule they cannot decide. | Test |
| FR-073-AC-6 | The same records and window give the same bytes, ordered by time, repository and number. | Test |
| FR-073-AC-7 | An existing log is left unchanged and is an error with exit 4 before any source is read. | Test |
| FR-073-AC-8 | A source that was not read is listed in the report, its facts are missing with the reason in every reading it bears on, and the command exits 1. | Test |

## Dependencies

- [FR-071](./FR-071-flow-check.md), the facts, the state derivation and the log format.
- [FR-067](./FR-067-review-merge-ready.md), the coverage and open-finding rules.
