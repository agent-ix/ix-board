---
id: US-012
title: Observe, forecast, manage and optimize the factory's work as an operating schedule
type: US
relationships:
  - target: "ix://agent-ix/ix-board/FR-088"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-089"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-090"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-091"
    type: traces_to
  - target: "ix://agent-ix/ix-board/FR-092"
    type: traces_to
---
# US-012: Observe, forecast, manage and optimize the factory's work as an operating schedule

## Story

**As a** program owner whose agents plan and build work in batches on shared lanes and hosts
**I want** one structured, replayable record of the plan, the work and its waits, views that show what is
moving, what is not and why, forecasts that are scored against what happened, and a recorded
change per round with its effect
**So that** I can tell what is going on without reading tickets, tune the constraint that
delays the finish, and trust a date only when the evidence supports it.

## Acceptance Examples (Illustrative)

- A change merged on GitHub while the plan still says Planned shows both, with the times; the fold makes only the one late-discovery move the lifecycle declares and counts the missing review as a finding.
- A ticket waiting on one prerequisite is offered as soon as that prerequisite is done, and the view names the holds of the others.
- A forecast issued on Monday is scored on Friday against the range it gave on Monday, however the plan changed.
- An intervention applied at one wake is judged at the next, or says there was not enough evidence.
