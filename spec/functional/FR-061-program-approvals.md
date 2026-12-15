---
id: FR-061
title: Authorize fixed ticket lists and one-time project starts
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-058"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-079"
    type: depends_on
---
# FR-061. Authorize fixed ticket lists and one-time project starts

## Description

The watcher SHALL observe by default. A planner can give a program explicit,
revocable grants. The orchestrator may append approved tickets to eligible
lanes. The planner may start an approved project once. Neither requires
model-generated progress reports.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-061-AC-1 | Store optional grants in the program document. Omit empty policy. Only the verified planner may approve or revoke with the revision read. Reject duplicate lanes, tickets and names across queues, missing work, conflicting revisions and grants outside the program. | Test |
| FR-061-AC-2 | Select only listed coding-ready leaf tickets in order. Skip blocked, started, assigned, spent or linked work and tickets lacking evidence. Check the current roster and program scope, expanded ownership and remaining inventory. The default target is two actionable tickets per eligible lane. | Test |
| FR-061-AC-3 | Only the verified orchestrator can replenish, and only in `ready_queue` mode; in `blocks` or `chunks` mode replenishment is refused with reason `assignment_mode`. Preserve prior references and the description, less any leading Block token. Require fresh evidence and an unpaused, verified session outside drain. Fence the append against concurrent ownership and program edits. Request planner attention for exhausted supply at most once per grant. | Test |
| FR-061-AC-4 | Approve a planned or backlog project by exact ID and version. Require its explicit prerequisites complete. Recheck live status, claim by revision before the mutation, verify Started by readback and retire the grant. Never retry an uncertain write. | Test |
| FR-061-AC-5 | Preview without changing grants or assignments. Expose independent replenishment, project activation and wake options. Refuse program-wide activation for a single-lane command. Report exclusions and failed effects. | Test |
| FR-061-AC-6 | An explicit clear-coordinator edit can unbind a coordinator only when enforcement is off. Existing roster separation still applies. | Test |

## Dependencies

- [FR-055](./FR-055-one-scope.md) supplies the program document and lane scopes.
- [FR-058](./FR-058-lead-recovery.md) supplies the verified session used for replenishment.
- ix-relay FR-079 fences the scope append.
