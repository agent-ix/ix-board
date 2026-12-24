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

`ix-board review gate` SHALL run before a shell command. It SHALL allow a command that does not mention a merge, judge a merge written in the plain form under [FR-067](./FR-067-review-merge-ready.md), and refuse every other command that mentions a merge. It is made to run as a Claude Code `PreToolUse` hook on the `Bash` tool. ix-board installs it nowhere.

The gate SHALL refuse when it cannot tell. It decides nothing about checks, conflicts or GitHub's branch protection.

## What the gate is

The gate is a guard on the direct path: a cooperating agent that types a merge. It does not read shell. It reads one plain form and refuses the rest, so it needs no claim about which shell forms run a merge.

It does not see a merge that the command text does not mention: words that come from variables, expansions or escape codes, an alias defined elsewhere, a script, another program or tool, or the web page. It is not a security boundary and does not prove that a merge was reviewed.

That proof is `flow check` ([FR-071](./FR-071-flow-check.md)) with a pack whose rule ties a merge to its review, such as `MergeNeedsReview`. It reads the merged head and the review records whatever path the merge took, for the repositories and the period it is run on. It judges the methods of the pack and not those of an assurance profile.

## Behavior

### Input

The command line is `--command`, else `tool_input.command` of the hook event on standard input. The event is read with a size limit of 1 MiB and a deadline of 5 seconds. An event of another tool than `Bash` has no command line and is allowed.

### Whether a command mentions a merge

The text is normalised: line continuations, backslashes, quotes and a `$` before a quote are removed, and it is lowercased. A word is a run of letters, digits and `_`. The command mentions a merge when it has the word `gh` and one of:

- the word `merge`;
- the text `/merge`, as in `gh api repos/<owner>/<repo>/pulls/<N>/merge`;
- the GraphQL mutations `mergePullRequest`, `enablePullRequestAutoMerge` or `enqueuePullRequest`.

A command that only speaks of a merge is refused too, such as a search, a commit message or `git merge` in one command with `gh`. There is no escape. Such a command is run apart from `gh`, or its text is put in a file.

### The plain form

```text
gh pr merge <N> -R <owner>/<repo> [--squash | --merge | --rebase] [--admin] --match-head-commit <sha>
```

`<N>` comes first and the flags follow in any order, each at most once. `<sha>` is the full commit hash and is required. `NAME=value` words may stand before `gh`. The command stands alone or is the last step of a chain joined by `&&`, whose other steps mention no merge. Every word of the line is written with letters, digits and `_ - . / : = @ % + , ~ ^`, so nothing in it is quoted, expanded, redirected or piped.

Any other command that mentions a merge is refused with one line that shows the plain form. That includes `--auto`, which merges later at a head nobody judged.

### Decision

The pull request is read from GitHub. A `<sha>` that is not its current head is refused. Its review records are found as `flow check` finds them: by the pull request their marker names, on any ticket. Each ticket's records are judged by FR-067 for that head. The merge is allowed when some ticket records a review, no ticket gives a reason against it and every required method has a record for the head on one of them.

The required methods are those of the pack and of the repository's assurance profiles at that head, as in FR-067. `--repo-dir` names the checkout where a `final-fix` diff is measured, as in FR-067; it defaults to the working directory.

The merge is refused when any of these holds: no pack is named or it cannot be loaded, the event cannot be read, the pull request, the assurance profiles or the records cannot be read, `--repo-dir` is no checkout of the pull request's repository, or the answer does not come within `--timeout`.

### Mode

`--mode`, else `IX_BOARD_MERGE_GATE`, is `enforce` (the default) or `report-only`. Any other value is reported and enforced. The program document's `enforce` is not used: it switches the coordinator's Stop reminders, and a merge command names a repository and no program.

### Output

One line per reason on standard error, and nothing on standard output. In `report-only` mode the lines are the same.

| Exit | Meaning |
|------|---------|
| 0 | the command mentions no merge, or the merge is allowed, or the mode is `report-only` |
| 2 | refused: Claude Code blocks the tool call and shows the lines to the agent |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-072-AC-1 | A command that does not mention a merge exits 0 with no output, and neither the pack, the network nor the mode is read. | Test |
| FR-072-AC-2 | A command that mentions a merge is never allowed unjudged: over a table of shell forms each one either mentions no merge, is the plain form, or is refused before any network read with the line that shows the plain form. Quotes, backslashes and line continuations inside a word do not hide the mention. | Test |
| FR-072-AC-3 | The plain form is judged alone, after an `&&` chain and after `NAME=value` words. A missing, short or repeated `--match-head-commit`, a missing `-R`, a URL or branch in place of the number, `--auto`, any other flag, a value on a flag that takes none and an earlier step that mentions a merge are each refused. | Test |
| FR-072-AC-4 | A merge is refused with one line per FR-067 reason, among them each required method of the pack or an assurance profile without a record for the head, and allowed when no reason applies. A head that is not the pull request's current head is refused. | Test |
| FR-072-AC-5 | A missing or invalid pack, an unreadable, oversized or late hook event, an unreadable pull request, unreadable assurance profiles, unreadable records, a `--repo-dir` of another repository and an answer later than `--timeout` are each refused and say what was not read. | Test |
| FR-072-AC-6 | `report-only` prints the lines `enforce` prints and exits 0. An unknown mode is named and enforced. | Test |
| FR-072-AC-7 | For the same pull request, head, pack and records the gate refuses whenever `flow check` gives `review_recorded` or `findings_resolved` as false. | Test |
| FR-072-AC-8 | The plugin carries the hook in `report-only` mode as an example file that no install activates. The documentation says how to add it, what the gate does not see, which finding shows that a merge was reviewed, and that the hook timeout must exceed `--timeout`. | Inspection |
| FR-072-AC-9 | A `final-fix` diff is measured in `--repo-dir`. | Test |

## Dependencies

- [FR-067](./FR-067-review-merge-ready.md), the readiness rule and the required methods.
- [FR-071](./FR-071-flow-check.md), the rule pack, how review records are found, and the finding on merged changes.
- Claude Code hooks: a `PreToolUse` command hook that exits 2 blocks the tool call.
