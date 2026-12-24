---
id: FR-072
title: Refuse a merge command that the review record does not allow
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-067"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1026
---
# FR-072: Refuse a merge command that the review record does not allow

## Description

`ix-board review gate` SHALL run before a shell command, find each pull-request merge in it and allow the command only when every one is ready to merge under [FR-067](./FR-067-review-merge-ready.md) with the review methods the rule pack requires. It is made to run as a Claude Code `PreToolUse` hook on the `Bash` tool. ix-board installs it nowhere.

The gate SHALL refuse when it cannot tell. It decides nothing about checks, conflicts or GitHub's branch protection.

## Behavior

### Input

The command line is `--command`, else `tool_input.command` of the hook event on standard input. An event of another tool than `Bash` has no command line and is allowed.

### Recognised merges

A merge is a simple command of the line that holds the words `gh`, `pr` and `merge` in this order, with only flags between them, whatever runs `gh`, such as `env` or `timeout`. The line is read as a shell reads it: lists, pipes, subshells, command substitutions, quotes, comments, redirections and here-documents. A quoted text or a here-document that only mentions a merge is not one. A text given to `sh`, `bash`, `dash`, `zsh`, `eval` or `ssh` is read as a command line of its own.

`gh pr merge --help` and `--disable-auto` merge nothing.

A merge made any other way is not recognised: a `gh` alias, a script, `gh api`, another tool, or a command whose words come from variables. The gate keeps a cooperating lead from merging too early. It is not a security boundary.

### What a merge must name

| Fact | From |
|------|------|
| the pull request | its number with `-R <owner>/<repo>`, or its URL |
| the head | `--match-head-commit` with the full commit hash |

Each must be written out. A shell variable or substitution in one of them is not known to the gate.

### Decision

The pull request is read from GitHub. Its review records are found as `flow check` finds them ([FR-071](./FR-071-flow-check.md)): by the pull request their marker names, on any ticket. Each ticket's records are judged by FR-067 for the head the command names. The merge is allowed when some ticket records a review, no ticket gives a reason against it and every required method has a record for the head on one of them.

The required methods are those of the pack and, with `--repo-dir`, of the repository's assurance profiles, as in FR-067. `--repo-dir` is also where a `final-fix` diff is measured and defaults to the working directory for that alone.

The merge is refused when any of these holds: no pack is named or it cannot be loaded, the merge does not name what it must, the command line or the event cannot be read, the pull request or the records cannot be read, or the answer does not come within `--timeout`.

### Mode

`--mode`, else `IX_BOARD_MERGE_GATE`, is `enforce` (the default) or `report-only`. Any other value is reported and enforced. The program document's `enforce` is not used: it switches the coordinator's Stop reminders, and a merge command names a repository and no program.

### Output

One line per reason on standard error, and nothing on standard output. In `report-only` mode the lines are the same.

| Exit | Meaning |
|------|---------|
| 0 | the command holds no merge, or every merge is allowed, or the mode is `report-only` |
| 2 | refused: Claude Code blocks the tool call and shows the lines to the agent |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-072-AC-1 | A command that holds no merge exits 0 with no output, and neither the pack, the network nor the mode is read. | Test |
| FR-072-AC-2 | Merges are found in lists, pipes, subshells, substitutions, nested shells and behind other programs, with the repository, number and head from every spelling `gh` accepts. Text that only mentions a merge in quotes, comments or here-documents is not a merge. | Test |
| FR-072-AC-3 | A merge without `--match-head-commit`, with a short or unexpanded head, without a repository or number, or with a flag `gh pr merge` does not have is refused, naming what could not be read, before any network read. | Test |
| FR-072-AC-4 | A merge is refused with one line per FR-067 reason, among them each required method without a record for the head, and allowed when no reason applies. | Test |
| FR-072-AC-5 | A missing or invalid pack, an unreadable hook event, an unreadable pull request, unreadable records and an answer later than `--timeout` are each refused and say what was not read. | Test |
| FR-072-AC-6 | `report-only` prints the lines `enforce` prints and exits 0. An unknown mode is named and enforced. | Test |
| FR-072-AC-7 | For the same pull request, head, pack and records the gate refuses whenever `flow check` gives `review_recorded` or `findings_resolved` as false. | Test |
| FR-072-AC-8 | The plugin carries the hook as an example file that no install activates, and the documentation says how to add it, what it does not recognise and that the hook timeout must exceed `--timeout`. | Inspection |

## Dependencies

- [FR-067](./FR-067-review-merge-ready.md), the readiness rule and the required methods.
- [FR-071](./FR-071-flow-check.md), the rule pack and how review records are found.
- Claude Code hooks: a `PreToolUse` command hook that exits 2 blocks the tool call.
