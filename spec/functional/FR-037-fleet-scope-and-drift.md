---
id: FR-037
title: Derive lane scope from hook evidence and feed drift
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-008"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-035"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-039"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-057"
    type: depends_on
---
# FR-037: Derive lane scope from hook evidence and feed drift

## Description

ix-board SHALL derive each lane's scope ticket from the worktree directory and git
branch its tool-call hook events touch, never from self-report. It SHALL compute
lane drift from that scope and the lane's assignment, and supply scope and drift
evidence as live inputs to `ix-board drift` ([FR-008](./FR-008-drift-signals.md)).

## Behavior

1. **Scope.** The scope window is configurable (default 10m). The scope of a lane is the ticket identifier parsed from the branch, else from the worktree directory name, of its most recent hook event with a `cwd` inside a git worktree, using the configured team keys. When events inside the window show two or more distinct tickets, the lane is `ambiguous`: the report carries the most recent ticket and the full list, and the drift rules are not evaluated for it. No ticket, or a `cwd` outside a worktree, yields no scope with reason `no_ticket` or `no_worktree`; an event whose hook record names no checked-out branch is outside a worktree, and its directory name is not read. The window is the one the confirmation of [FR-035](./FR-035-fleet-assign.md) clips at the order send time. A parsed identifier absent from the ix-board cache is `unresolved`. Scope is computed on read; ix-board keeps no scope store.
2. **Drift** is one or more of: `not_assigned` (scope not in the lane's
   assignment), `not_in_plan` (scope not in any lane's assignment or the ready
   queue), `priority_inversion` (lane WORKING while a higher-ranked assigned ticket
   waits and the lane's scope is not that ticket). Each finding carries lane, scope,
   rule and evidence times. A lane with no assignment record yields `no_assignment`
   and no other rule.
3. **Live inputs.** The fleet evidence supplies the `herdr_busy`-equivalent lane
   busy state, the lane's attributed work, and GitHub branch/PR/commit evidence
   used by `drift` where those inputs are otherwise absent. An input absent from
   fleet evidence stays absent; it is not synthesized.
4. The derived ticket is the lane's **observed** ticket. It is compared with the lane
   scope of [FR-055](./FR-055-one-scope.md): an observed ticket outside the scope is an
   `out_of_scope` notice. The window is configured as `observed_window_secs`.
   The relay lane scope record of the session now at the lane is read and reported beside the
   derived scope; it never replaces it. When the record names one ticket and the branch names
   another, `fleet status` adds a `scope_mismatch` notice naming both and chooses neither.

5. **Drift history.** Each `fleet tick` SHALL record every drift finding in the ledger ([FR-039](./FR-039-fleet-ledger.md)) as a `drift_finding` row (lane, rule, scope, evidence times), opened by the first tick that reports it and closed by the first later tick in which the lane has no finding of that rule for that scope. A lane whose scope is `ambiguous` or without scope has its open findings left open and gains none. The lane-minutes with a finding are those between `opened_at` and `closed_at` in which the lane's ledger interval is `WORKING`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-037-AC-1 | Hook events with cwd in worktree `ix-board-swm-208` on branch `swm-208-x` set scope SWM-208; branch takes precedence over directory name when they differ. | Test |
| FR-037-AC-2 | Events within the window naming two distinct tickets give `ambiguous` with the most recent ticket and the list and no drift finding; a switch to a new ticket older than the window yields the new scope; no ticket and a cwd outside a worktree give `no_ticket` and `no_worktree`. | Test |
| FR-037-AC-3 | Scope outside the assignment gives `not_assigned`; scope outside assignments and ready queue gives `not_in_plan`; a WORKING lane on a lower-ranked ticket while a higher-ranked assigned ticket waits gives `priority_inversion`. | Test |
| FR-037-AC-4 | Self-reported scope text in a message or pane never changes the derived scope. | Test |
| FR-037-AC-5 | A `drift` fixture run supplies lane busy state and branch/PR/commit evidence from fleet evidence, and signal output matches the same fixture supplied through the existing explicit inputs. | Test |
| FR-037-AC-6 | A parsed ticket not in the cache gives `unresolved`; an observed ticket outside the lane scope gives `out_of_scope`; no scope store is created or written. | Test |
| FR-037-AC-7 | A `not_assigned` finding present in ticks 1 and 2 and absent in tick 3 gives one `drift_finding` row opened at tick 1 and closed at tick 3; a different rule or scope on the same lane gives its own row. | Test |
| FR-037-AC-8 | A lane that becomes `ambiguous` keeps its open finding open and gains no new row; the drift lane-minutes share over a fixture equals the hand-computed value counting only `WORKING` minutes. | Test |
| FR-037-AC-9 | `fleet status` reads each lane's scope through relay-core and reports it per row as `scope`, its first ticket reference as `current`, and the hook-derived ticket as `observed`. When the observed ticket is not in the lane scope the report adds one `out_of_scope` notice naming both; two lanes sharing a project or initiative reference add one `scope_overlap` notice (FR-055). | Test |

## Dependencies

- Delivery split. The scope derivation of behavior 1 (`ambiguous`, `no_ticket`, `no_worktree`, branch before directory; AC-1 and the derivation part of AC-2) is built by SWM-211 in `fleet::scope` and is read by `fleet assign`. The `unresolved` check against the cache (part of AC-6), drift (behavior 2), live inputs (3), `scope_mismatch` (4), drift history (5) and AC-3 to AC-8 are owned by SWM-213 and are not built.
- [FR-034](./FR-034-fleet-lane-status.md) hook events and [FR-035](./FR-035-fleet-assign.md) assignments. ix-relay PR #52 SHALL provide hook events carrying `cwd` and `branch` through relay-core (target contract, ix-relay PR #52).
