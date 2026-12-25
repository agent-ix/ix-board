---
id: FR-064
title: Recover lead duties from Linear records
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-057"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-062"
    type: depends_on
---
# FR-064. Recover lead duties from Linear records

## Description

While a code lead is idle, a reviewer can return a verdict or a team can post a ready train item. Explicit checks and scheduled recovery SHALL reconcile these records with current ownership and GitHub evidence. The only action is a request to recheck the outstanding duty. A comment grants no permission to assign work, approve a change or merge a pull request.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-064-AC-1 | Accept a reviewer or reviewer-dispositions marker with matching repository, SR identifier, PR number and full current head on the assigned started ticket. Require an unambiguous PASS or FAIL heading. A newer matching disposition supersedes that review. FAIL requests resolution and PASS requests verification. Keep distinct PR and worker duties eligible after the review reminder has been spent. | Test |
| FR-064-AC-2 | Only an integrator with a current ticket-only train-queue request may consume READY records. Require the domain, a linked started program issue with resolved dependencies, an open non-draft PR and its current full head. Collapse duplicate READY lines and consider every eligible head in order, skipping spent reminders. A return, withdrawal, drop or landing closes the row. A later repost starts a new request. | Test |
| FR-064-AC-3 | Use only records since assignment. Reject incomplete pages and ambiguous evidence. Retain all ordinary lead protections including session, scope, pause, project, dependency, execution, claim and delivery checks. | Test |
| FR-064-AC-4 | Stop, fleet and roster readers SHALL use cached evidence only. Match program, lane, scope revision, session, role binding and current PR head. Expire evidence within 60 seconds. Never include comment bodies or commands in the projection or reminder. | Test |

## Operational bounds

Each check can make one three-second Linear request covering up to 32 assigned tickets and 100 matching comments. Queue verification considers up to 32 PRs. An incomplete read cannot nominate an item. A queue with no verified item cannot fall back to an unconditional batch request. Existing explicit single-PR requests retain their original semantics.

## Dependencies

- FR-057 and FR-062, declared in the frontmatter relationships.
