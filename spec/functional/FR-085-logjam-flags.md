---
id: FR-085
title: Flag started tickets that are stuck, with cause, action and owner
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-004"
    type: implements
  - target: "ix://agent-ix/ix-board/FR-070"
    type: depends_on
provenance:
  source: SWM-1078
description: logjam lists the started tickets of a program idle past a threshold, each with the cause of the wait, an action and an owner, and prints not recorded where no structured fact gives one.
dependencies:
  - FR-070
---
# FR-085: Flag started tickets that are stuck, with cause, action and owner

## Description

`ix-board logjam [--program <name>] [--stuck-after <duration>]` SHALL list every started leaf ticket of the program's scope whose last activity is older than the threshold. It is read-only. Ticket prose never decides a cause.

## Behavior

### Which tickets

A ticket is flagged when its workflow-state type is `started`, its state name is not `Paused`, it has no child tickets in the snapshot, and its `last_activity_at` (FR-070) is older than `--stuck-after`. The default is `30m`; the grammar is that of `--stalled-after`. A ticket with no known last activity is not flagged. Rows are ordered by longest idle first, then by identifier.

### Cause

The first matching rule names the cause:

1. `dependency`: a direct prerequisite is not completed or canceled. Evidence lists the open prerequisites. A prerequisite missing from the snapshot counts as open but is not listed, and the action is to find the unrecorded prerequisite.
2. `review`: a linked pull request is open or a draft. Evidence is its URL.
3. `api limit`: the shared Linear allowance is in a server cooldown that has not ended.
4. `not recorded`: nothing above applies.

Build queue, failing main and waiting on the owner are not read. A ticket they explain shows `not recorded`, and the report names these causes in `causes_not_read`.

### Action and owner

The action is fixed per cause: finish or unblock the open prerequisites; review and merge the pull request, or mark a draft ready or close it; wait for the cooldown to end. A flag with cause `not recorded` has action `not recorded`. The owner is the assignee of the first open prerequisite for `dependency`, otherwise the ticket's assignee, and `not recorded` when none is named.

### Output

Text prints one line per flag with ticket, idle minutes, cause, action and owner. `--json` prints `schema_version`, `program`, `snapshot_fetched_at`, `stuck_after_seconds`, `causes_not_read` and `flags` with `ticket`, `title`, `idle_seconds`, `cause`, `evidence`, `action` and `owner`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-085-AC-1 | Only started, non-Paused tickets idle longer than the threshold are flagged. | Test |
| FR-085-AC-2 | An open prerequisite gives `dependency`, owned by that prerequisite's assignee; an open or draft pull request gives `review`; a merged pull request explains nothing. | Test |
| FR-085-AC-3 | An unexpired cooldown gives `api limit` only when no dependency or review applies. | Test |
| FR-085-AC-4 | With no structured cause, the cause and action print `not recorded`, and so does an unassigned owner. | Test |
| FR-085-AC-5 | A parent ticket is not flagged and rows run longest idle first. | Test |
| FR-085-AC-6 | `--stuck-after` defaults to 30 minutes and accepts a duration. | Test |

## Dependencies

- [FR-070](./FR-070-scope-blocked-and-stalled.md) last activity and the stalled threshold grammar.
