---
id: FR-062
title: Observe lane capacity and coordination transitions
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-058"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-059"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-079"
    type: depends_on
---
# FR-062. Observe lane capacity and coordination transitions

## Description

The board SHALL reuse mechanically observed evidence and provide bounded diagnostics without requiring lead-authored worker reports.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-062-AC-1 | A complete fresh parent-bound worker graph allows the panel to distinguish zero occupied slots from an unavailable sample. Publish the verified lead session, occupancy and capacity only for a complete observation. | Test |
| FR-062-AC-2 | Use ticketed ix-build requests with matching owner and assignment epoch. Prevent duplicate starts during an active build, without spending worker slots. A recent terminal result on an eligible started ticket can support an inspection duty. A short-lived cached veto must match the session and scope and cannot create a duty. | Test |
| FR-062-AC-3 | Select one bounded tracker refresh for scoped registered lanes, including a changed assignment on a busy lane. Journal only changed tracker, cached PR, build and recovery evidence. Cached PR records are filled only by the writers named in FR-059-AC-6, never by status, lead list or signal annotation. Deduplicate concurrent snapshots, reject older samples, expire evidence after a day and bound each program stream to 4096 entries. Diagnostic writes cannot trigger recovery. | Test |
| FR-062-AC-4 | Provide a read-only recent events command for the selected program and optional roster lane. Bound reads, exclude unrelated lanes and avoid host probes or external tracker queries. | Test |

## Dependencies

- [FR-058](./FR-058-lead-recovery.md) supplies recovery evidence.
- [FR-059](./FR-059-fleet-signals.md) names the PR record writers.
- ix-relay FR-079 stores the scope epochs.
