---
id: FR-063
title: Show all leads and their responsibilities by host
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-059"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-062"
    type: depends_on
---
# FR-063. Show all leads and their responsibilities by host

## Description

A coordinator SHALL see which session is active and what each lead owes, even while its turn is closed. Reading the roster SHALL spend no claim, send no message and change no assignment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-063-AC-1 | Include every registered program lane once, grouped by host. Keep unassigned, missing and request-only lanes visible. Preserve ticket order and project identity across every status. | Test |
| FR-063-AC-2 | Report session activity separately from execution, assignment, responsibility and attention. A closed turn with no running tasks does not imply that assigned work is complete. Only a verified idle lead with current actionable evidence and no pending input may be recommended for attention as actionable. | Test |
| FR-063-AC-3 | Distinguish a verified session transition from the latest observed commit, ticket completion, PR opening or merge, or build finish during the assignment. Name the source. Absent evidence remains unknown. Retain unresolved tickets and conflicts and never infer completion from missing data. | Test |
| FR-063-AC-4 | Show linked PRs, review evidence, worker observations and bounded recent decisions for the lane and assignment. Historical observations cannot authorize work. | Test |
