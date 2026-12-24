---
id: FR-076
title: Report scheduled reviews and role obligations from declared records
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1027
---
# FR-076: Report scheduled reviews and role obligations from declared records

## Description

`ix-board schedule reviews` SHALL read the `review_plan`, `review_result` and `corrective_action` records of one directory and apply the reader rules of `agent-ix/spec-objects-quality` FR-004 and FR-001, for each plan, each record it covers and one evaluation date. It holds no plan, role, cadence or criterion of its own.

`ix-board schedule obligations` SHALL read a declaration of a role's obligations and a list of recorded actions, and say for each obligation whether it is done. It holds no obligation, role or interval of its own. The declaration (`coordinator-obligations/1`) names each obligation by `id`, `title` and `every`, an ISO 8601 duration.

Neither command writes anything or reads the network.

## Behavior

### Reviews

- A result counts for a record under a plan when it follows the plan, reviews the record, has the plan's `reviewer_role`, has outcome `meets` or `gaps-found`, and is not dated after the evaluation date. The last review is the last counted one by `reviewed_on`, then by id as text.
- The next due date is the last review plus the plan's cadence (years and months first, a missing day becoming the last day of the month, then weeks and days); `next_review` has no effect after a review unless the plan has no cadence and `next_review` is later than the review. Without a review it is `next_review`. Otherwise it is reported as unknown with the reason. A record is overdue when the evaluation date is later than the due date.
- Each plan has its own last review, due date and open findings for a record.
- A criterion of the plan that is not the Check of a Scores row of the last review is reported.
- Findings of every result that follows the plan and reviews the record are open by their disposition, by a later follow-up `not-met` (also after `fixed`), or by a duplicate id, and closed by a later counted `met`, or by a closed corrective action that does not read as open and was last checked after the newest evidence. A finding of a result that does not count is marked. A corrective action that names a finding, or its result, and is not `closed` or `cancelled`, keeps it open. A corrective action whose `review` Sources rows and `addresses` links do not match keeps every finding of the results it names open, and is reported. A `cancelled` action has no effect.
- A Scores follow-up row (`RR-001#FND-001`) that names no finding of an earlier result of the same plan with a record in common is reported.
- A file that cannot be read is listed and does not stop the rest.
- Exit status: 0 when no record is overdue, none has an unknown due date, and nothing is open or unresolved; 1 otherwise; 3 when the directory or the date cannot be read.

### Obligations

- An obligation is done when its newest action at or before the time of the check is within `every` of that time. One with no action is not done.
- An action that names no declared obligation is reported.
- Exit status: 0 when every obligation is done and no action is unknown; 1 otherwise; 3 when a file cannot be read or is invalid.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-076-AC-1 | `--on` takes `YYYY-MM-DD`; any other text is refused with exit 3. | Test |
| FR-076-AC-2 | A result of another role, a `not-assessed` result, one that reviews another record and one dated after the evaluation date do not count; of two on one day the later id is the last review. | Test |
| FR-076-AC-3 | The next due date is the last review plus the cadence whatever `next_review` says, one month after 31 January is the last day of February, a record is overdue the day after its due date and not on it, and without a review the due date is `next_review`. | Test |
| FR-076-AC-4 | A criterion with no Scores row in the last review is named. | Test |
| FR-076-AC-5 | A finding `fixed` is open again after a later `not-met` follow-up and closed by a later counted `met`; one of a result that does not count is marked. | Test |
| FR-076-AC-6 | A closed corrective action checked after the review closes an open finding; one that is not closed keeps it open; one checked on the day of the review does not close it. | Test |
| FR-076-AC-7 | A corrective action whose Sources row names a finding its result does not have is reported and keeps the findings of that result open. | Test |
| FR-076-AC-8 | A follow-up row that names no earlier finding is reported. | Test |
| FR-076-AC-9 | An obligation with an action within `every` is done; one with an older action, or none, is not; an action for an undeclared obligation is reported. | Test |
| FR-076-AC-10 | A declaration with another format or an `every` that is not a duration is refused. | Test |
