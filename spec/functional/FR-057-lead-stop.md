---
id: FR-057
title: Evaluate an assigned code lead at a Stop attempt
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-001"
    type: depends_on
---
# FR-057: Evaluate an assigned code lead at a Stop attempt

## Description

The lead guard SHALL evaluate one registered delivery lane with an explicit
ticket scope, a verified local relay snapshot and fresh cached tracker evidence.
It SHALL leave other hooks intact. Its mandate covers new coding starts only.
An empty start queue carries no claim that the lead has completed its duties.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-057-AC-1 | `lead check` reports explicit assigned, completed, canceled, remaining and occupied counts plus the next safe coding start in lane order. It excludes closed tickets, non-coding steps, inactive projects, unresolved blockers and work already reported in flight. It never mutates scope or consumes an attempt. | Test |
| FR-057-AC-2 | Missing, foreign, ambiguous, stale or conflicting evidence, a pause or exhausted capacity prevents a block. Program membership and lane address must match. Enforced Stop also requires the current local session and pane. | Test |
| FR-057-AC-3 | Only a main Stop event with an explicit false recursion flag and explicit `--enforce` can block. Other events, subagents, malformed input, storage failures and deadlines allow Stop. Output is a JSON object and a continuation identifies one ticket. Observation mode reports UNKNOWN with a reason on stderr for unavailable evidence. | Test |
| FR-057-AC-4 | Concurrent enforced attempts against the same program, lane, scope write and candidate share at most one persistent nudge. Restarted sessions cannot claim it again. A new assignment with identical ticket IDs and a new relay write time has a new budget. | Test |
