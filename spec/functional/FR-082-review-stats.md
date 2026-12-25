---
id: FR-082
title: Count review methods, rounds and findings per ticket
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-066"
    type: depends_on
provenance:
  source: SWM-1078
---
# FR-082: Count review methods, rounds and findings per ticket

## Description

`ix-board review stats --ticket <key>` (repeatable) SHALL read the review records on each ticket and print one JSON object with, per ticket and in total, the live review records by method, the disposition rounds recorded for them, the findings they raised by severity and the findings the fix rounds introduced by severity. It reads only the marker lines and data blocks of the records of FR-066; ticket prose counts for nothing. It writes nothing.

## Behavior

- A review is live when it did not lose its SR id to an earlier record (FR-066). Its findings are those of its data block.
- Rounds are the distinct `round` values of the dispositions records bound to the review. Findings a fix introduced are the `new_findings` of those records, each finding id counted once.
- A record that cannot be read, or that lost its SR id, is listed under `skipped` with its comment id and reason, and counted nowhere.
- A ticket that cannot be read is listed under `unreadable`; the others are still reported and the exit status is 4. Otherwise it is 0.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-082-AC-1 | Reviews are counted by method, and each review's findings by severity. | Test |
| FR-082-AC-2 | Rounds are the distinct rounds of the bound dispositions records; a fix-introduced finding repeated in a later round counts once. | Test |
| FR-082-AC-3 | An unreadable record and an SR id collision loser are listed as skipped and not counted. | Test |
| FR-082-AC-4 | A ticket that cannot be read is listed as unreadable and does not stop the others. | Test |
| FR-082-AC-5 | The exit status is 0 when every ticket was read and 4 when one was not; a ticket named twice is counted once. | Test |

## Dependencies

- [FR-066](./FR-066-review-post.md), the review records it reads and the SR id ownership rule.
