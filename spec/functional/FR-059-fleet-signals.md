---
id: FR-059
title: Separate lane activity from work that needs attention
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-034"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-057"
    type: depends_on
---
# FR-059 Separate lane activity from work that needs attention

A lane may receive input during an open turn. The operator needs to see
transport, execution, artifact age and duties independently.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-059-AC-1 | Show the native parent turn separately from a uniquely verified session’s relay inbox and in-flight counts. Missing or mismatched evidence leaves counts unknown. Queued input alone never changes a lane to BLOCKED. | Test |
| FR-059-AC-2 | Show the age of the pane branch’s last commit when ahead of origin/main. Flag a quiet branch at the configured working-without-progress interval. A future, absent or unrelated commit supplies no progress. Branch silence alone never proves a session idle. | Test |
| FR-059-AC-3 | For a selected program, fleet status, tick and coordinator use the lead decision for the same session and scope. Expose the action, ticket, subject and evidence gaps. Missing evidence remains unknown. Observation does not consume a recovery claim. | Test |
| FR-059-AC-4 | Preserve these signals and the assignment timestamp as a fleet.signals evidence item on status and tick ledger rows, readable through lane_tick_rows. Retain no message contents. | Test |
| FR-059-AC-5 | When live signals are available, coordinator and tick advise only the selected actionable duty with a closed turn and clear relay queue. Do not route a request-only specialist into general work, or suggest a second push while a message awaits delivery. | Test |
