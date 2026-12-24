---
id: FR-079
title: Report scheduled reviews and role obligations from declared records
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1027
---
# FR-079: Report scheduled reviews and role obligations from declared records

## Description

`ix-board schedule reviews` SHALL read the `review_plan`, `review_result`, `corrective_action` and `Rubric` records of one directory and apply the reader rules of `agent-ix/spec-objects-quality` FR-004 and FR-001, for each plan, each record it covers and one evaluation date. It holds no plan, role, cadence or criterion of its own.

`ix-board schedule obligations` SHALL read the `## Obligations` table of the kb note `Coordinator obligations` and a list of recorded actions, and say for each obligation whether it is done. It holds no obligation, role, interval or clock time of its own. `ix-board schedule record` appends an action for a declared obligation.

None of the three reads the network. Only `record` writes, and only its actions file.

## Behavior

### Reviews

- A result counts for a record under a plan when it follows the plan, reviews the record, has the plan's `reviewer_role`, has outcome `meets` or `gaps-found`, and is not dated after the evaluation date. The last review is the last counted one by `reviewed_on`, then by id as text.
- The next due date is the last review plus the plan's cadence (years and months first, a missing day becoming the last day of the month, then weeks and days); `next_review` has no effect after a review unless the plan has no cadence and `next_review` is later than the review. Without a review it is `next_review`. Otherwise it is reported as unknown with the reason. A record is overdue when the evaluation date is later than the due date.
- Each plan has its own last review, due date and open findings for a record.
- The criteria of a plan are its `## Criteria` and every check of each rubric it is assessed against. A criterion that is not the Check of a Scores row of the last review is reported. A rubric that is not among the records is a fault of the plan, because its checks cannot be named.
- Findings of every result that follows the plan and reviews the record are open by their disposition, by a later follow-up `not-met` (also after `fixed`), and closed by a later counted `met`, or by a closed corrective action that does not read as open and was last checked after the newest evidence. A finding of a result that does not count is marked. A finding stays open whatever a later follow-up says when its result has the id twice, or a corrective action whose references do not resolve names its result.
- A corrective action that names a finding, or its result, and is not `closed` or `cancelled`, keeps it open. A corrective action resolves when each `review` Sources row names a result that it addresses and a finding that result has once, and each review result it addresses is named by such a row. It may address other records, such as an incident, which no row names. A `cancelled` action has no effect.
- A Scores follow-up row (`RR-001#FND-001`) that names no finding of an earlier result of the same plan with a record in common is reported.
- A file of one of the four types that cannot be read or does not fit its type is listed as unread and does not stop the rest.
- Exit status: 0 when at least one plan was found and no record is overdue, none has an unknown due date or an unchecked criterion, nothing is open, unresolved or unread, and no plan has a fault; 1 otherwise; 3 when the directory or the date cannot be read. `--on` is `YYYY-MM-DD` with a two-digit month and day.

### Obligations

- The table has the columns `Id | Title | Role | Every | At | Zone | Window`. A row has `Every` (an ISO 8601 duration of days or less, no years or months) or `At` (clock times `HH:MM`, separated by commas) with `Zone` (a fixed offset such as `-08:00`) and `Window` (a duration), and not both.
- An `Every` obligation is done when its newest action at or before the time of the check is no older than `Every`.
- An `At` obligation has a deadline at each time of each day in `Zone`. It is done when an action is dated from `Window` before the latest deadline at or before the time of the check until `Window` before the next deadline.
- An action that names no declared obligation is reported. `--role` limits the check to one role. With `--program` in place of `--actions`, the actions are those of that program, in `obligations/<program>.jsonl` in the user state directory next to the fleet ledger; `schedule record` appends there and creates the directory.
- Exit status: 0 when every obligation checked is done and every action names a declared one; 1 otherwise; 3 when a file cannot be read or the table is invalid.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-079-AC-1 | `--on` takes `YYYY-MM-DD`; any other text, `2026-1-1` included, is refused with exit 3. | Test |
| FR-079-AC-2 | A result of another role, a `not-assessed` result, one that reviews another record and one dated after the evaluation date do not count; of two on one day the later id is the last review. | Test |
| FR-079-AC-3 | The next due date is the last review plus the cadence whatever `next_review` says, one month after 31 January is the last day of February, a record is overdue the day after its due date and not on it, and without a review the due date is `next_review`. | Test |
| FR-079-AC-4 | A criterion with no Scores row in the last review is named. | Test |
| FR-079-AC-5 | A finding `fixed` is open again after a later `not-met` follow-up and closed by a later counted `met`; one of a result that does not count is marked. | Test |
| FR-079-AC-6 | A closed corrective action checked after the review closes an open finding; one that is not closed keeps it open; one checked on the day of the review does not close it. | Test |
| FR-079-AC-7 | A corrective action whose Sources row names a finding its result does not have is reported and keeps the findings of that result open. | Test |
| FR-079-AC-8 | A follow-up row that names no earlier finding is reported. | Test |
| FR-079-AC-9 | An `Every` obligation with an action within its interval is done and one with an older action is not; an `At` obligation is judged by its latest deadline, so a report written in the window before 07:00 is done until the evening window opens and is not done after the 17:00 deadline passes without one; an action for an undeclared obligation is reported. | Test |
| FR-079-AC-10 | A table with another header, a row with years or months in `Every`, both or neither of `Every` and `At`, a time not written `HH:MM`, a zone that is not an offset, or an `Every` that is not a duration is refused. | Test |
| FR-079-AC-11 | The checks of a rubric the plan is assessed against are criteria; one missing from the last review is named, and a rubric that is not among the records is a fault that makes the check not clean. | Test |
| FR-079-AC-12 | A later `met` does not close a finding whose result has the id twice, or that a corrective action with an unresolved reference names. | Test |
| FR-079-AC-13 | A corrective action that addresses a review result and also an incident resolves, and closes the finding it names. | Test |
| FR-079-AC-14 | A finding whose Summary holds an escaped pipe, in a record with Windows line ends, is still read as open. | Test |
| FR-079-AC-15 | A directory with no plan, a file that does not fit its type, and an unreadable file each make the check not clean. | Test |
| FR-079-AC-16 | `schedule record` appends an action for a declared obligation, creating the file, and refuses an undeclared one. | Test |
| FR-079-AC-17 | The recorded cases of `agent-ix/spec-objects-quality` v0.1.0 (its valid corpus, its review-reader corpus and the plans of its two cases with no cadence and no next review), read through `schedule reviews`, give the answers that module's tests state for which results count, due and overdue dates, the plan's cadence, criteria not checked, open findings, corrective actions, unresolved references, findings found again, results that do not count, and unresolved follow-ups. The records are read from a checkout named by `IX_BOARD_QUALITY_MODULE`; none is copied into this repository. | Test (needs the checkout; prints SKIPPED without it) |
| FR-079-AC-18 | `schedule record` and `schedule obligations` take `--program` in place of `--actions`: the actions file is `obligations/<program>.jsonl` beside the fleet ledger in the state directory, created with its directory on the first record; a program name that is not plain is refused. `--declared` may come from `IX_BOARD_OBLIGATIONS`. | Test |
| FR-079-AC-19 | The recorded cases of the kb (`rules/coordinator-obligations/cases`, format `obligation-case/1`), read with the declared note `Coordinator obligations`, give through `schedule obligations` the duties each case says are done, both when the actions are written to a file and when each is recorded by `schedule record`; an action for a duty the note does not declare is refused by `schedule record` and reported by `schedule obligations`. The checkout is named by `IX_BOARD_KB`; without it the test prints SKIPPED. | Test (needs the checkout) |

## Dependencies

- **Upstream rules**: `agent-ix/spec-objects-quality` FR-004 (review plans and results, and their reader rules) and FR-001 (corrective actions, and when a closed one reads as open). The `Rubric` record is from `agent-ix/spec-artifacts-process`.
- **Declared obligations**: the kb note `Coordinator obligations` (`agent-ix/kb`, its `## Obligations` table).
- [FR-071](./FR-071-flow-check.md): the shared time helpers.
