---
id: FR-068
title: Report a broken tool, credential or host to the program's feedback project
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-039"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
---
# FR-068: Report a broken tool, credential or host to the program's feedback project

## Description

`ix-board problem report` SHALL let any lane report a broken tool, credential or host, or tool output that contradicts an artifact, in one call. It files one ticket in the selected program's feedback project, or links the open ticket for the same problem, and records a ledger row. It replaces ad hoc messages to a coordinator about tooling faults: the ticket is the work item and the ledger row is what a coordinator reads.

## Behavior

- **Inputs.** `--kind` (`tool`, `credential`, `host` or `contradiction`), `--tool` (the tool, credential or host), `--invocation`, `--expected`, `--actual` and `--symptom`, each non-empty. The symptom is a short stable phrase the caller chooses, with no timestamp, identifier or path that changes between occurrences; nothing derives it from the actual result. The program is `--program P`, else the caller's program ([FR-055](./FR-055-one-scope.md)).
- **Feedback project.** The program document's `feedback_project` names the Linear project, set with `ix-board program set P --feedback-project <name>` and shown by `program show`. A program without one is refused with `no_feedback_project`, naming that command. The ticket's team is the project's only team when it has exactly one, whatever the program's `linear_team` is; a project with several teams uses the one keyed by the program's `linear_team`. Otherwise the report is refused as invalid and nothing is filed.
- **Dedup.** The fingerprint is the first 16 hex digits of SHA-256 over the kind, the tool and the symptom, each with whitespace collapsed and without case; the actual result and the invocation do not count, so a timestamp in the output never splits a problem into two tickets. The filed ticket's description starts with the marker `<!-- ix-board-problem:<fingerprint> -->`. The search reads every page of the project's open tickets (state type neither completed nor canceled) that carry the marker, up to 1,000, and the oldest by creation time gets a comment with this occurrence (invocation, expected, actual, reporter) and the outcome is `linked`; otherwise one ticket is filed with the title `<kind> problem: <tool>: <symptom>` (at most 120 characters), the marker, the three results and the reporter, and the outcome is `filed`.
- **Credentials.** The invocation, expected and actual results go to the ticket and the ledger as given; the command has no redaction. The caller SHALL never pass a credential value, token or key: a `credential` report names the credential and where it is configured, not its value, and the help says so. No credential of the command's own configuration (the tracker API key) reaches its output, its tracker requests, the ticket or an error.
- **Ledger row.** After the ticket is filed or linked the command appends one `note` row of kind `problem_report` ([FR-039](./FR-039-fleet-ledger.md)) at relay time, with the verified reporter address as `author_addr`, the ticket identifier, the title as text and a JSON `detail` holding the kind, tool, invocation, expected, actual, fingerprint, outcome and project. It creates no action and no escalation rung. When the relay time cannot be read or the ledger cannot be written the ticket stays filed or linked and the command exits 5 naming it.
- **No relay message.** The command sends no relay message: ix-board has no notification seam for it, and a coordinator reads `fleet ledger query note_rows --kind problem_report`. Tracker access goes through the repository's Linear GraphQL client.

## Exit status

| Exit | Meaning |
|------|---------|
| 0 | filed or linked, ledger row written |
| 2 | the program sets no feedback project; nothing filed |
| 3 | invalid input or no team for the ticket; nothing filed |
| 4 | tracker failure; nothing filed |
| 5 | filed or linked, ledger row not written; the message names the ticket |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-068-AC-1 | `program set P --feedback-project <name>` stores `feedback_project` in the program document and `program show` prints it; `problem report` for a program without it is refused with `no_feedback_project` and exit 2, naming the command that sets it. | Test |
| FR-068-AC-2 | A report with no open ticket for its fingerprint files exactly one ticket in the feedback project, on the project's only team, or, when the project has several teams, on the one keyed by the program's `linear_team`, with the marker, the title, the invocation, the expected and actual results and the reporter in it. A project with several teams that has none keyed by the program's `linear_team`, or with several teams and no `linear_team`, and an empty input are refused as invalid with no ticket created; a tracker failure files nothing. | Test |
| FR-068-AC-3 | `--symptom` is required and non-empty. Two reports with the same kind, tool and symptom, ignoring case and spacing, have one fingerprint whatever their actual results and invocations; another tool or symptom has another. With open tickets carrying the fingerprint, the search reads every page and a report comments this occurrence on the oldest such ticket, files none, and the outcome is `linked`. | Test |
| FR-068-AC-4 | Each filed or linked report appends one `note` row of kind `problem_report` with relay time, the reporter as author, the ticket identifier and a detail holding the kind, tool, invocation, expected, actual, fingerprint, outcome and project, readable through `note_rows --kind problem_report`, and no action or rung row. | Test |
| FR-068-AC-5 | The exit status is 0 for filed or linked, 2 for no feedback project, 3 for invalid input, 4 for a tracker failure and 5 when the ledger row was not written; `problem report --help` names the inputs, the dedup rule and the exit table. | Test |
| FR-068-AC-6 | No credential of the command's own configuration reaches its tracker requests, the ticket, its output or its errors: requests carry no authorization header value or key in their variables, and a tracker failure names no part of the API key. `problem report --help` states the caller's duty never to pass a credential value, token or key. | Test |

## Dependencies

- [FR-039](./FR-039-fleet-ledger.md) `note` table and `note_rows` view.
- [FR-019](./FR-019-program-scope-check.md) program registry, which holds `feedback_project` and `linear_team`.
