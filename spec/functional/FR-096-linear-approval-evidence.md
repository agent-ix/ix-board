---
id: FR-096
title: Read from Linear's own history which account approved a change by moving its issue
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-066"
    type: depends_on
---
# FR-096: Read from Linear's own history which account approved a change by moving its issue

## Description

`ix-board review approval` SHALL read one issue's complete history from Linear and return the
evidence that one pinned user account moved the issue into one workflow state, which the caller
counts as an approval. The caller pins every identity beforehand and compares the evidence with its
own configuration. The command makes only read requests, matches only ids and never a name, and
returns evidence only when every check holds.

## What the evidence does not say

- It names the Linear account that moved the issue and the time. It does not say that a human did
  it: an agent that holds that account's credential leaves the same history. A gate that needs a
  human's approval therefore needs an approver account whose credentials no agent holds.
- It does not say that the account was entitled to approve.
- The digests are not signed. They show that two outputs are equal, not where an output comes from.
  A caller runs the command itself and accepts no evidence that another party hands over.
- The pinned state should not be a completed or canceled one. Linear can close an issue
  automatically, and such a move can carry a user's id.
- An import is recognised by the import record that Linear returns with the event. Linear answers
  `null` when that record is no longer accessible, and the command cannot tell then.

## Request

| Input | Meaning |
|-------|---------|
| `--workspace-id` | The Linear organization the issue belongs to. |
| `--issue-id` | The issue. Its key, such as `TEAM-12`, is not an id and is refused as another issue. |
| `--state-id` | The workflow state whose entry is the approval. |
| `--event-id` | The history event that moved the issue. |
| `--actor-id` | The user account that approved. |
| `--max-age-seconds` | Longest time since the event for which the approval counts. Required, at least 1. |
| `--expires-at` | RFC 3339 time from which the approval no longer counts. Optional. |

`--max-age-seconds` is required because an expiry alone has no bound: a caller could give one years
after the move. The command sets no longest age of its own; the caller's policy does. An
`--expires-at` only ends the approval earlier. The earlier end counts.

## Reading the history

- Every page is read, archived events included. Linear returns the newest event first.
- Each page also returns the organization, the issue id and key, its current state, its last
  update, its archive time and whether it is in the trash. After the last page the first page is
  read again. A difference in any of these or in the events of the first page is a change during
  the read.
- Every requested field must be in the answer. One without a value is `null`. An answer that leaves
  out a field, such as the mark of an automatic close or the bot of an event, is not a history: an
  absent mark is never read as a change that was not automatic.
- A move is an event that names a state left or a state entered. Each move leaves the state that
  the move before it entered, and the newest move entered the issue's current state.
- A read stops at 50 pages of 100 events and then gives no evidence.

## Evidence

The evidence is one JSON object. Times are RFC 3339 text in UTC with milliseconds.

| Field | Meaning |
|-------|---------|
| `format` | `linear-approval/1`. |
| `workspace_id`, `issue_id`, `state_id`, `event_id`, `actor_id` | The pinned ids, as Linear returned them. |
| `ticket` | The issue's current key. It is reported and never matched, because it changes when the issue changes team. |
| `event_at` | When the event occurred. |
| `expires_at` | The end of `--max-age-seconds`, or `--expires-at` when that is earlier. |
| `read_at` | The time of the command's own clock after the last read. |
| `events_read` | The number of events in the complete history. |
| `history_digest` | SHA-256 of the history: an array, newest event first, of objects with `id`, `at`, `from_state_id`, `to_state_id` and `actor_id`. Two reads of an unchanged history give the same value. |
| `digest` | SHA-256 of this object without `digest`. |

Both digests are lowercase hexadecimal over canonical JSON: keys sorted, no whitespace, UTF-8.
A missing state or actor is `null`.

No name, email address, title, description or comment is requested from Linear.

## Refusals

A refusal is one JSON object `{"error", "message"}`. The message is fixed text for its reason and
holds nothing that Linear returned. The checks run in the order of this table and the first that
fails is returned.

| `error` | Cause | Exit |
|---------|-------|------|
| `invalid_request` | An id is empty, longer than 256 characters or has a character other than letters, digits, `-` and `_`, or the expiry is not RFC 3339. | 3 |
| `expired` | The expiry has already passed. Linear is not asked. | 1 |
| `read_failed` | A request failed, or its answer is not a history or leaves out a requested field. | 4 |
| `history_truncated` | A page says that more follows without a new cursor or without events, or the page limit is reached. | 4 |
| `changed_during_read` | The issue or its history changed between the first and the last request. | 4 |
| `wrong_workspace` | The credential reads another organization. | 1 |
| `wrong_issue` | Linear returned another issue, or an event of another issue. | 1 |
| `trashed` | The issue is in the trash. | 1 |
| `archived` | The issue is archived. | 1 |
| `event_repeated` | An event id occurs more than once. | 1 |
| `event_out_of_order` | An event is newer than the one before it, two moves have the same time, or an event is later than the read. | 1 |
| `event_missing` | The pinned event is not in the history. | 1 |
| `history_broken` | A move does not follow the move before it, or the newest one did not enter the current state. | 1 |
| `wrong_state` | The pinned event did not move the issue from another state into the pinned one. | 1 |
| `team_moved` | The pinned event also moved the issue between teams, which can set a state that nobody chose. | 1 |
| `imported` | The pinned event came from an import. | 1 |
| `not_a_person` | The event names a bot, an integration, an application or no user, or is an automatic close. | 1 |
| `wrong_actor` | Another user made the move. | 1 |
| `actor_mismatch` | The account that Linear returned with the event has another id than the event's actor. | 1 |
| `actor_inactive` | The user's account is deactivated or no longer available. | 1 |
| `moved_out` | A later move left the state, even when the issue came back. | 1 |
| `expired` | The approval expired by the time of the read. | 1 |

A credential that cannot be read gives `tracker` with exit 4, as in `review post`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-096-AC-1 | For an approval that holds, the command exits 0 and prints exactly the fields of the evidence table, over a history of several pages. `digest` and `history_digest` can be recomputed as described, and a changed history gives another `history_digest`. | Test |
| FR-096-AC-2 | Every page is requested with the cursor of the page before it, and the first page is requested again after the last. A failed page, a page that says more follows without a new cursor or events, a history over the page limit, an answer that leaves out a requested field, and a change of the organization, the issue, its key, state, update time, archive time, trash mark or newest events between requests each give their reason and no evidence. | Test |
| FR-096-AC-3 | An event that is missing, repeated, out of order or from another issue, an issue or workspace other than the pinned one, an archived or trashed issue, and a chain of moves with a gap each give their reason and no evidence. Out of order is judged on full fractional seconds. | Test |
| FR-096-AC-4 | An event that entered another state, or left and entered the same one, or that another user made, gives its reason, also when a name would match. A bot, integration, application, automatic close or missing user gives `not_a_person`, a deactivated or removed account gives `actor_inactive`, and an account with another id than the event's actor gives `actor_mismatch`. A move that came with a change of team gives `team_moved` and one from an import gives `imported`. | Test |
| FR-096-AC-5 | A later move out of the state is refused, also when the issue was moved back in. | Test |
| FR-096-AC-6 | An approval is refused from its expiry on, whether `--expires-at` or `--max-age-seconds` ends it first. An expiry that has passed and an invalid id or time are refused before any request to Linear. A command without a maximum age, also when it has an expiry, or with a maximum age of zero is refused, and a later expiry never extends the maximum age. | Test |
| FR-096-AC-7 | Every request to Linear is a query that asks for no name, email address or issue text. A refusal prints only its reason and fixed message, without the credential or any part of Linear's answer, and exits with the status of the table. | Test |
| FR-096-AC-8 | The help states that the evidence names an account and not a human, that the approver account's credentials must be held by no agent, that the digest is not signed so that the caller runs the command itself, and that the pinned state should not be a completed one. | Test |

## Dependencies

- [FR-066](./FR-066-review-post.md), the tracker client, its credential and the `review` commands.
