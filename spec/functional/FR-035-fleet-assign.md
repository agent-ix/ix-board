---
id: FR-035
title: Assign an ordered ticket list to a lane through relay work data
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-034"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-037"
    type: depends_on
---
# FR-035: Assign an ordered ticket list to a lane through relay work data

## Description

The `ix-board fleet assign <lane> <name|ref>... [--description TEXT]` command SHALL resolve the
references ([FR-055](./FR-055-one-scope.md)), send one assignment message to the
lane through the relay library, write the lane scope through relay-core, record the assignment in the fleet ledger,
print `sent` and exit. It does not wait for the lane. Whether the lane works the first ticket
is the fleet engine's scope ([FR-037](./FR-037-fleet-observed-ticket-and-drift.md)).
The command SHALL NOT store assignments in `PLAN-*.md` or any prose file.

## Behavior

1. The command validates every ticket against the ix-board cache and fails before
   any send when a ticket is unreadable, Done, Canceled or merged.
2. The command refuses a ticket already present in another lane's assignment and
   names that lane. The command fails before any send.
3. When the exact text fits, the command sends one relay message whose body contains, per ticket in order, the
   identifier, title, state, description and acceptance criteria exactly as read,
   plus the queue position. The message carries no deadline and asks for no receipt.
4. The command writes the lane scope through relay-core. ix-board accepts the write only from the caller that is the `orchestrator` of a registered program whose roster lists the lane (an accidental-write guard, not authentication); the relay refuses a lane on a stale host with `host_registry_stale`. The command SHALL check both conditions before sending, report a refusal and exit non-zero without sending.
5. The relay reserves tickets and queues the message to the verified, unpaused lane
   in one transaction against the observed lane revision. A rejected transaction
   leaves the previous scope unchanged and records no ledger row. Repeating the
   current order for the same session and content reuses the stored assignment.
6. The command prints `sent` with the lane and tickets and exits 0 once the message is
   sent, the list is stored and the row is recorded. It does not wait, and it reads no
   receipt.
7. A later `assign` replaces the list; the ledger retains the previous list
   ([FR-039](./FR-039-fleet-ledger.md)).
8. **Ticket id length.** A first ticket id over 64 bytes is refused before any send.
9. **Ledger row.** One `assignment_history` row holds one assignment: `lane`, `ticket` (the ordered ticket ids joined by commas), `assigned_at` (the send time), `sender_role` and `sender_addr`. The command sets `replaced_at` on the lane's earlier rows, which the ledger retains. The row is written to the ledger the `[fleet]` configuration resolves (`IX_BOARD_LEDGER_PATH`, `ledger_path`, the state directory).
10. **Further refusals, before any send.** The command refuses: the caller's own lane (`own_lane`); a lane with no unique registered session (`no_recipient`); a compact reference over the relay message limit of 4096 bytes; and ticket text holding a character the relay refuses as unsafe (bidirectional controls, zero-width characters and other control characters except newline and tab).
11. **Failures are reported, never dropped.** If the ledger write fails after enqueue, the command prints `queued, ledger_unwritable` and exits 4. Enqueue proves neither delivery nor acknowledgement.
12. **Exit codes.** `0`: sent. `3`: a refusal before any send (unreadable, closed or duplicate tickets, `not_orchestrator`, `own_lane`, `invalid_lane`, `unknown_lane`, `host_registry_stale`, `no_recipient`, a ticket held by another lane, an oversized or unsafe message, a ticket id over 64 bytes). `4`: an operational failure: the relay cannot be read or connected, the assignment transaction fails or its outcome is unknown, or the ledger cannot be written after the send.

13. The target lane must appear in exactly one program roster. Its orchestrator
    and scope come from that same program document. Check all requested references
    and read the tickets from one fresh tracker snapshot before sending.
14. When exact text exceeds 4096 bytes, send one compact message with ordered
    reference keys and instructions to verify the stored scope and read full
    tickets before acting. Refuse unsafe text even when the message would be compact.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-035-AC-1 | After an `assign` the relay fake holds the ordered list for the lane address and no `PLAN-*.md` file is read or written. | Test |
| FR-035-AC-2 | When the text fits, the message body carries each ticket's identifier, title, state, description and acceptance criteria byte-for-byte equal to the fixture in order, and carries no deadline. | Test |
| FR-035-AC-3 | A failed send or stale revision leaves the stored list unchanged, sends nothing and records no ledger row. | Test |
| FR-035-AC-4 | A ticket in another lane's assignment is refused with that lane named and no send; an unreadable, Done, Canceled or merged ticket fails before any send. | Test |
| FR-035-AC-5 | A successful `assign` prints `sent` and exits 0 without waiting and without reading any receipt. | Test |
| FR-035-AC-7 | A second `assign` replaces the stored list and the ledger retains both lists with timestamps. A replay of the current assignment retains its original row. Distinct claims for the same lane and millisecond retain separate rows even when both ticket lists are empty. | Test |
| FR-035-AC-8 | A caller that is not the program's `orchestrator`, and a lane the relay marks stale (`host_registry_stale`), each make the command exit non-zero before any send and write no list. | Test |
| FR-035-AC-9 | A first ticket id of 65 bytes fails before any send. | Test |
| FR-035-AC-13 | A compact reference over 4096 bytes, ticket text with an unsafe character, the caller's own lane and a lane with several registered sessions are each refused before any send. | Test |
| FR-035-AC-14 | A ledger write failure after enqueue prints `queued, ledger_unwritable` and exits 4. The exit codes follow behavior 12. | Test |
| FR-035-AC-16 | The relay receipt read the ledger uses for action sends ([FR-039](./FR-039-fleet-ledger.md)) follows the page cursor until none remains; it is bounded at `RECEIPT_EVENT_CAP / RECEIPT_PAGE_CAP + 1` pages and fails when the bound is reached; a strict coverage reason fails the read while the remaining reasons are reported as gaps. `fleet assign` never reads receipts. | Test |
| FR-035-AC-17 | Missing or ambiguous roster ownership, missing program scope, stale evidence and references outside the program prevent dispatch. Ticket membership includes descendants and project or initiative membership. | Test |
| FR-035-AC-18 | Oversized safe ticket text yields a single bounded message identifying the ordered scope and directing the recipient to verify scope and read full tickets. The stored scope is unchanged by message compaction. | Test |

## Dependencies

- A new ix-relay requirement (PR #52) SHALL own an ordered ticket list per lane address, writable by `fleet assign` and readable by ix-board. Until it exists `fleet assign` cannot store lists.
- Ticket text is read through the [FR-001](./FR-001-ready-queue.md) and [FR-017](./FR-017-batch-issue-read.md) readers.
