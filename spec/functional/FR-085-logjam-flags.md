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

`ix-board logjam [--program <name>] [--stuck-after <duration>] [--no-pull-requests]` SHALL list every started leaf ticket of the program's scope whose last activity is older than the threshold. It is read-only. Ticket prose never decides a cause.

## Behavior

### Which tickets

A ticket is flagged when its workflow-state type is `started`, its state name is not `Paused`, it has no child tickets in the snapshot, and its `last_activity_at` (FR-070) is older than `--stuck-after`. The default is `30m`; the grammar is that of `--stalled-after`. A ticket with no known last activity is not flagged. Rows are ordered by longest idle first, then by identifier.

### Cause

The first matching rule names the cause:

1. `dependency`: a direct prerequisite is not completed or canceled. Evidence lists the open prerequisites. A prerequisite missing from the snapshot counts as open but is not listed, and the action is to find the unrecorded prerequisite.
2. `review`: a linked pull request is open or a draft. Evidence is its URL.
3. `waiting on the owner`: the plan holds the ticket, or the batch that holds it, with `--on owner` (`plan hold <item> --reason <text> --on owner`). The match is the hold's `on` field being exactly `owner`, ignoring case; the reason is never read. Evidence is the hold's reason.
4. `build queue`: `ix-build status` lists a request of the ticket that is queued or admitted and not finished. Evidence lists the request ids. The status is that of the host the command runs on.
5. `failing main`: the check rollup of the default branch of a repository of the ticket's change in the plan (its repository and those of its radius) is `FAILURE` or `ERROR`. Evidence lists the repositories. A ticket not in the plan has none.
6. `api limit`: the shared Linear allowance is in a server cooldown that has not ended.
7. `not recorded`: nothing above applies.

The build queue and the checks of main are read once per run and only when a ticket is flagged: `ix-build status` once, and one GraphQL request per repository of the flagged tickets' changes, never one per pull request. A cause whose source could not be read for a flagged ticket is listed in `causes_not_read`, with the reason in `not_read_reasons`, and a ticket it would explain shows `not recorded`. A run that flags nothing lists none. A repository whose checks cannot be read drops `failing main` only for the tickets of that repository. The plan's holds are always read. `--no-pull-requests` skips the checks of main: no GitHub request is made.

### Action and owner

The action is fixed per cause: finish or unblock the open prerequisites; review and merge the pull request, or mark a draft ready or close it; the owner answers the hold and it is released; wait for ix-build to admit the request; fix the failing checks of main; wait for the cooldown to end. A flag with cause `not recorded` has action `not recorded`. The owner is the assignee of the first open prerequisite for `dependency`, `owner` for `waiting on the owner`, otherwise the ticket's assignee, and `not recorded` when none is named.

### Output

Text prints one line per flag with ticket, idle minutes, cause, action and owner. `--json` prints `schema_version`, `program`, `snapshot_fetched_at`, `stuck_after_seconds`, `causes_not_read`, `not_read_reasons` and `flags` with `ticket`, `title`, `idle_seconds`, `stuck_since_ms` (last activity plus the threshold, Unix milliseconds), `cause`, `evidence`, `action` and `owner`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-085-AC-1 | Only started, non-Paused tickets idle longer than the threshold are flagged. | Test |
| FR-085-AC-2 | An open prerequisite gives `dependency`, owned by that prerequisite's assignee; an open or draft pull request gives `review`; a merged pull request explains nothing. | Test |
| FR-085-AC-3 | An unexpired cooldown gives `api limit` only when no dependency or review applies. | Test |
| FR-085-AC-4 | With no structured cause, the cause and action print `not recorded`, and so does an unassigned owner. | Test |
| FR-085-AC-5 | A parent ticket is not flagged and rows run longest idle first. | Test |
| FR-085-AC-6 | `--stuck-after` defaults to 30 minutes and accepts a duration. | Test |
| FR-085-AC-7 | A ticket with a queued or admitted ix-build request is `build queue` when no dependency, review or owner hold applies; a finished request, or one of another ticket, is not; an unreadable status lists `build_queue` in `causes_not_read` with the reason. | Test |
| FR-085-AC-8 | A ticket whose plan repository's main checks are `FAILURE` or `ERROR` is `failing main` after the causes above it; `SUCCESS`, `PENDING` and no checks are not; unreadable checks list `failing_main` in `causes_not_read`. | Test |
| FR-085-AC-9 | A plan hold on `owner`, of the ticket or of its batch, even when the other holds on something else, is `waiting on the owner` with owner `owner`; a hold on anything else is not. | Test |
| FR-085-AC-10 | A replayed stuck ticket shows no flag at or before the limit, and cause, action and owner just after it. | Test |
| FR-085-AC-11 | A flag's `stuck_since_ms` is its last activity plus the threshold, in Unix milliseconds. | Test |
| FR-085-AC-12 | With `--no-pull-requests` the checks of main are not read and no GitHub request is made; `failing_main` is listed in `causes_not_read` with the reason `not read: GitHub reads off`. | Test |

## Dependencies

- [FR-070](./FR-070-scope-blocked-and-stalled.md) last activity and the stalled threshold grammar.
