---
id: FR-056
title: Check skill command references against the command trees
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
---
# FR-056: Check skill command references against the command trees

## Description

`ix-board skills check <path>...` SHALL scan every `SKILL.md` and `references/*.md`
under the paths and extract each `ix-board …` and `agent-msg …` invocation found in
inline code spans and fenced code blocks. It SHALL fail, exiting non-zero and listing
`file:line` with the reason, when an invocation names a subcommand path or a `--flag`
that does not exist.

## Behavior

1. `ix-board` invocations are checked against ix-board's own command tree, including
   global flags.
2. `agent-msg` invocations are checked by running `agent-msg <subcommand path> --help`
   once per distinct path and reading the flags and subcommands it lists; results are
   cached for the run. An `agent-msg` that cannot run is reported, not passed.
3. Positional placeholders (`<P>`, `ADDR`, `…`, `...`, quoted text) are allowed. A placeholder
   where a subcommand is expected is resolved as follows: an alternation of subcommand names
   (`<status|plan>`) is checked once per alternative, and a finding of any alternative is
   reported; an opaque placeholder (`<name>`) stands for an unknown subcommand, so the words
   after it are not checked. Text
   after a shell operator (`|`, `&&`, `;`, `>`, `2>`) is not part of the invocation.
4. The command prints each finding as `file:line: reason` and exits 0 only when there
   is none.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-056-AC-1 | Invocations in inline code and fenced blocks of `SKILL.md` and `references/*.md` are extracted with their line numbers; other Markdown files and prose are ignored. | Test |
| FR-056-AC-2 | An unknown ix-board subcommand or flag is reported as `file:line` and makes the command exit non-zero; valid invocations with placeholders pass. After an alternation in subcommand position each alternative is checked: `ix-board scope <status\|plan> --program QSL` passes and `ix-board scope <status\|plan> --nope` is reported; after an opaque placeholder (`ix-board scope <name> --nope`) nothing is checked. | Test |
| FR-056-AC-3 | `agent-msg` paths and flags are validated from cached `--help` output, and an unknown subcommand or flag is reported. | Test |
| FR-056-AC-4 | The plugin skills in this repository pass `skills check`. | Test |

## Dependencies

- The ix-board command tree (clap), read in process.
- `agent-msg <path> --help` for `agent-msg` invocations; unavailable help is reported as a finding.
