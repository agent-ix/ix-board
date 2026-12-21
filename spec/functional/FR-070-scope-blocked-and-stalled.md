---
id: FR-070
title: Report blocked and stalled work per scope group
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-004"
    type: implements
  - target: "ix://agent-ix/ix-board/FR-012"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-045"
    type: depends_on
provenance:
  source: SWM-960
description: Scope status counts blocked and stalled tickets per project, milestone and no-milestone group and dates each in-progress ticket's last activity, so a dashboard shows where work waits without a second query.
dependencies:
  - FR-012
  - FR-045
---
# FR-070: Report blocked and stalled work per scope group

## Description

`scope status` SHALL report, for every project, milestone and no-milestone group it already reports progress for, how many tickets are blocked and how many are stalled, and SHALL date the last activity of every in-progress ticket. The existing blocker layers attribute a blocker to scope roots but not to a project; these counts do.

## Behavior

### Last activity

Every `ScopeIssue` carries `last_activity_at`: the latest of the issue's Linear `updatedAt` and, for each linked pull request, its `created_at`, `updated_at` and `merged_at`, as the RFC 3339 text Linear or GitHub gave. It is null when none of them is known. A `prs` entry carries `updated_at`, read from the `updatedAt` of the attachment metadata Linear stores (as `created_at` and `merged_at` are), or null when the metadata lacks it.

### Blocked

A ticket is blocked when its workflow-state type is `started`, its state name is not `Paused`, and at least one of its direct `blocked by` issues is not completed or canceled. A prerequisite with no record is not proven completed and counts as open. Unresolved prerequisites still affect ready-work selection for tickets that have not started.

### Stalled

A ticket is stalled when its workflow-state type is `started`, it is neither Paused nor blocked, and its `last_activity_at` is older than the stalled threshold. A ticket without a `last_activity_at` is not stalled. `--stalled-after <duration>` sets the threshold in the same grammar as `--closed-since`; the default is `4h`.

### Leaf issues only

Both counts range over the same countable leaf issues that `progress` counts. A parent issue is never counted as blocked or stalled, so a group's `blocked` plus `stalled` never exceeds its open leaf work.

### Paused

A ticket in a state named `Paused` (workflow-state type `backlog`) is not in progress, not stalled, not blocked and not ready.

### Output

Each project, each milestone, the no-milestone group and the outside-projects group carry integers `blocked` and `stalled`. The JSON response carries `blocked_is_in_progress: true` to distinguish these counts from older responses. Terminal output prints `blocked N` and `stalled N` beside the group's progress.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-070-AC-1 | A scope with one blocked, one stalled and one active ticket reports `blocked` 1 and `stalled` 1 on the project holding them and 0 on any other project. | Test |
| FR-070-AC-2 | `last_activity_at` is the latest of the issue's update time and its pull requests' created, updated and merged times, and null when none is known. | Test |
| FR-070-AC-3 | `--stalled-after` changes the stalled count, defaults to 4 hours and accepts a duration. | Test |
| FR-070-AC-4 | A ticket in the `Paused` state counts as neither in progress, stalled, blocked nor ready. | Test |
| FR-070-AC-5 | The JSON response carries `blocked_is_in_progress: true` to distinguish these counts from older responses. Terminal output prints `blocked N` and `stalled N` for each group. | Test |
| FR-070-AC-6 | `blocked` and `stalled` count leaf issues only: a parent issue that would otherwise be blocked or stalled is not counted. | Test |
| FR-070-AC-7 | Each milestone, the no-milestone group and the outside-projects group carry their own `blocked` and `stalled`, counted over that group's issues. | Test |

## Dependencies

- [FR-012](./FR-012-scope-status-and-ready-queue.md) scope status.
- [FR-045](./FR-045-scope-activity.md) pull-request facts and the window grammar.
