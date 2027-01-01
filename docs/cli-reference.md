---
type: reference
---
# CLI reference

Run `ix-board <command> --help` for current usage.

## ix-board

```text
Deterministic Linear project controls and cached reads for ready work and project context.

Usage: ix-board [OPTIONS] <COMMAND>

Commands:
  lead           Check a single code lead or handle an opt-in Stop event
  review         Record a review on the tracker ticket, or check whether a PR's review allows a merge
  problem        Report a broken tool, credential or host to the program's feedback project
  flow           Check a program's changes against a declared rule pack, or replay the pack's cases
  schedule       Report scheduled reviews that are due or overdue, and whether declared obligations are done
  plan           Show and change the stored plan of a program: its changes, batches and landing groups
  coordinator    Check scoped coordinator obligations and bounded Claude Stop reminders
  failures       Propose human-reviewed clusters for failed tests from stdin
  cache          Inspect shared cache and quota state without resolving credentials
  auth           Manage the Linear API key in the operating system credential store
  next           Show ready work in the selected program or an explicit Linear team
  project-chunk  Return a project's goal, milestones, open tickets, and blocker layers
  search         Search structured project and issue fields
  issues         Read multiple exact Linear issues in one cached workspace request
  agents         Say whether each agent in a team's herdr workspaces is working right now
  fleet          Fleet lane commands
  cadence        Check and run recurring program jobs
  hygiene        Inspect or clean build-host worktree output
  host           Check local host authentication and build capacity
  build          Compare build-host capacity telemetry
  drift          Render a deterministic drift report from versioned structured evidence
  retro          Measure whether a team's work is converging and keep the measurements
  project        Update one of the two supported Linear project fields
  scope          Set, show and report the scope of a program or a lane
  program        Show, create, check and edit programs: roles, repositories and lane rosters
  skills         Check skill files against the ix-board and agent-msg command trees
  roadmap        List initiatives and projects with current progress and issue counts
  reconcile      Compare a project's Linear state with its linked GitHub pull requests and branches
  chain          Expand blocker chains from one issue or every open ticket in a program scope
  orphans        List unprojected open and completed tickets in the scope's project teams
  help           Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
  -V, --version                      Print version
```

## ix-board failures cluster

Propose human-reviewable clusters from Cargo test output or failing rows copied
from a test ledger. The command reads stdin and consults the latest first-parent
commit that touched each reported Rust file. Clustering is heuristic; confirm
the proposed cause before assigning work.

```bash
cargo test 2>&1 | ix-board failures cluster --repo .
pbpaste | ix-board failures cluster --repo /path/to/repository
```

Each block lists its failing tests, normalized error signature, likely cause
commit and files. The first line reports the number of failing tests and
proposed causes. Input with no recognizable failing tests exits with an error.

## ix-board auth

```text
Manage the Linear API key in the operating system credential store

Usage: ix-board auth [OPTIONS] <COMMAND>

Commands:
  login   Save a Linear API key; prompt with masked feedback by default
  status  Report the active key source without displaying the key
  logout  Remove the saved key from the OS credential store
  help    Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board auth login

```text
Save a Linear API key; prompt with masked feedback by default

Usage: ix-board auth login [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --stdin                        Read the key from stdin for scripts instead of prompting
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board auth status

```text
Report the active key source without displaying the key

Usage: ix-board auth status [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board auth logout

```text
Remove the saved key from the OS credential store

Usage: ix-board auth logout [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board review post

Record one review method's result, or one disposition round, as one marked
comment on the pull request's Linear ticket. The command allocates the SR id,
builds the marker and data block from the SpecReview file, refuses duplicates
and GitHub targets, posts the comment, reads it back and adds `has-review`.

```bash
ix-board review post --ticket TEAM-12 --pr example-repo#42 \
  --repo example-org/example-repo --method code-review --lang rust \
  --head <full sha> --model <model id> --run <run id> \
  --file "$SCRATCHPAD/team-12-code-review.md"

ix-board review post --ticket TEAM-12 --pr example-repo#42 \
  --repo example-org/example-repo --method code-review \
  --head <full sha checked> --model <model id> --run <run id> \
  --round 1 --mergeable yes --file "$SCRATCHPAD/team-12-code-review.md"
```

Record every method of a review run in one call. Repeat `--method` and `--file`
in pairs, for one ticket, pull request, head and round. Give `--lang` once, or
once for each record:

```bash
ix-board review post --ticket TEAM-12 --pr example-repo#42 \
  --repo example-org/example-repo --head <full sha> \
  --model <model id> --run <run id> \
  --method code-review --lang rust --file "$SCRATCHPAD/team-12-code-review.md" \
  --method spec-review --lang spec --file "$SCRATCHPAD/team-12-spec-review.md"
```

The ticket's review history is read once for the whole call, so six records cost
8 Linear requests instead of 18. A record that breaks a rule stops the call
before anything is posted. A record the ticket already holds is refused as a
duplicate and the others are posted: to complete a call that was cut short, run
it again.

The SpecReview file carries the data the comment posts:

- `## Findings` holds the findings table. A `(placeholder)` row marks a clean
  review.
- `## Review data` holds one fenced `yaml` block with `clean`, `scope`,
  `findings` and `bindings`, exactly as posted.
- `## Dispositions (round N)` holds one fenced `yaml` block with
  `dispositions` and, when the round found a defect, `new_findings`. Those
  new findings are also listed in a `## New findings (disposition pass N)`
  table.
- `## Summary` is posted after the verdict heading. `## Notes` is posted as
  one `Notes:` line.

After a review the allocated id is written into the file's frontmatter, so
the disposition round reads the same id. `--visibility`, `--quoin` and
`--module` default to `gh repo view`, `quoin --version` and
`quoin module list`.

For one repository on one ticket, an SR id belongs to the earliest reviewer
record that carries it. A later reviewer record with the same repository and SR
id is a collision loser, and every reader ignores it. After posting, the
command reads the review records that changed meanwhile. If its record lost, the outcome is
`sr_id_collision` (exit 6) with `collision.winner_comment_id` and
`collision.loser_comment_id`. Run the same command again: it allocates the next
free id, or is refused as a duplicate when the winner already records this pull
request, method and head.

Output is one JSON object with `outcome`, `sr_id`, `comment_id`, `label`,
`read_back` and `sr_file_id_updated`. A refusal or failure prints
`{"error": <code>, "message": ...}`. With several records it is
`{"records": [...]}`: one such object for each, in the order given, with its
`method` and `file`. The exit status is then 4 when a record has 4, else the
highest status of the records.

The error `write_unknown` means that Linear did not say whether it wrote the
comment and does not list it. The command never sends a comment twice. Run it
again: a comment that did arrive is refused as a duplicate. A comment that a
request limit held back was not posted, and is a `tracker` failure.

| Exit | `review post` | `review merge-ready` |
|------|---------------|----------------------|
| 0 | posted, read back, SR id unique | ready |
| 1 | - | not ready |
| 2 | refused, this record not posted | refused (GitHub target) |
| 3 | invalid input, nothing posted | invalid input, pack or `--repo-dir` |
| 4 | tracker failure, or posted and the read-back failed (comment id given), or not known to be posted (`write_unknown`) | tracker failure, or the assurance profiles were not read |
| 6 | posted, SR id collision | - |
| 7 | posted, SR file id not written | - |

With several records the status speaks for one of them, and others may have been
posted: each object of `records` says what became of its record.

## ix-board review merge-ready

Say whether a pull request's review record allows a merge.

```bash
ix-board review merge-ready --ticket TEAM-12 --pr example-org/example-repo#42 \
  --head <full sha to merge> --pack path/to/pack
```

The required review methods are declared, not chosen by the caller:

| `from` | Methods |
|--------|---------|
| `pack` | `required_reviews.methods` of the rule pack given with `--pack` or `IX_BOARD_FLOW_PACK`, else the directory `[flow] pack` names in `~/.config/ix-board/config.toml` |
| `assurance_profile` | `review_policy.operations` of each active `AssuranceProfile` record in mode `require` under `spec/` of the repository, read from GitHub at `--head`; read only with a pack |
| `risk_level` | `review_methods` of the risk level a program's plan records for `--ticket` (`plan radius set --risk`); read only when the pack names a `risk_file`. When several plans record one, the highest level counts |
| `flag` | each `--method`, which adds a method and never removes one |

The JSON lists them in `required_methods` and says `required_from: "pack"`, or
`"flags"` when no pack is named by the flag, the environment or the configuration file. Without a pack only `--method` counts.
`assurance_profile_read` says whether the profiles were read, and `risk_level`
names the level, ticket and program whose methods were added. A ticket no plan
holds, or one with no level recorded, needs only the pack's and the profiles'
methods. When the program plans cannot be read the command exits 4; a recorded
level the risk record does not declare exits 3. `review gate` applies the level
of each ticket the pull request's title or branch names, and refuses when the
plans cannot be read.

With a pack, name the pull request as `<owner>/<repo>#<n>`. The command exits 4
when a profile may be unread: GitHub does not answer, a profile does not parse, a
file is not whole text, `spec/` holds more than 5000 `.md` files, or one lies
more than 8 directories deep. Links and submodules are not followed.

A method from the pack or a profile needs a record for the head to merge. Its
review, or a disposition round recorded after it, must cover that head. A later
review by another method does not carry it. A method matches a record whose method
is the same text: `spec-review/integrity` does not stand for `spec-review`.

The result is not ready, with each reason named, when the ticket has:

- no reviewer record for the pull request (`no_review_record`);
- no reviewer record for a required method, or none for this head when the
  method is declared (`method_not_reviewed`, with `reviewed_head` for an older
  record);
- an incomplete record for the pull request (`invalid_record`);
- a reviewer record of the pull request that lost its SR id and has not been
  posted again (`sr_id_lost`, with both comment ids);
- a dispositions record naming the pull request that binds to no live review
  (`unbound_dispositions`);
- an artifact with findings and no dispositions record
  (`artifact_without_dispositions`);
- a finding whose latest outcome is `still-open` or missing, unless a
  `final-fix` lead record on the covering chain names it (`finding_open`);
- a head that is not covered from the reviewed head (`head_not_covered`).

Collision losers are ignored as reviews and reported as `sr_id_lost` until the
review is posted again. A dispositions
record belongs to the live review with the same repository, SR id and pull
request; one without `pr=` binds only when exactly one reviewer record,
loser or not, carries that repository and SR id. The reviewed head is the `head` of the
latest reviewer or bound dispositions record of the pull request. It covers the
merge head directly, or through a chain of `rebase` lead records with `exit=0`
and `final-fix` lead records whose diff, measured with `git diff --numstat` in
`--repo-dir`, adds and deletes at most one line each. `--repo-dir` defaults to the
working directory; a given one must have a remote of the pull request's repository. Lead-record commit values
must be full hashes. A `final-fix` record closes findings only when it is on
the chain to the merge head.

The JSON is on stdout whether ready or not. Exit status follows the table under
`review post`.

## ix-board review stats

Count review figures per ticket from the review records on the ticket.

```bash
ix-board review stats --ticket SWM-1078 --ticket SWM-1077
```

For each ticket the JSON has the live reviews (`sr_id`, `pr`, `method`), their
findings by severity, the disposition rounds recorded for them and the findings
the fix rounds introduced (`new_findings`), then `totals` with the reviews by
method. A record that cannot be read, or that lost its SR id, is listed under
`skipped` and counted nowhere. Only the marker lines and data blocks are read.
Exit status 0, or 4 when a ticket cannot be read (the others are still reported
and the failed ones are under `unreadable`).

## ix-board review approval

Read one issue's complete history from Linear and print the evidence that one
user account approved a change by moving the issue into one workflow state. It is
made for another program that must check that approval. Nothing is written to
Linear.

```bash
ix-board review approval --workspace-id <organization id> --issue-id <issue id> \
  --state-id <state id> --event-id <history event id> --actor-id <user id> \
  --max-age-seconds <seconds>
```

Every pin is an id. Names and issue keys are never matched. `--max-age-seconds`
is required, because an expiry alone could lie any time after the move, and the
command sets no longest age of its own. `--expires-at <RFC 3339 time>` is
optional and can only end the approval earlier. The command reads every page of
the history, then reads the first page again and refuses when anything changed
meanwhile.

What the caller must take care of:

- The evidence names the Linear account that moved the issue, not a human. An
  agent that holds that account's credential leaves the same history. A gate that
  needs a human's approval needs an approver account whose credentials no agent
  holds.
- Whether the account was entitled to approve is for the caller to decide, and so
  is comparing the ids with its own configuration.
- The digest is not signed, so anyone can make an output with a matching one. Run
  the command yourself and accept no output that another party hands over.
- Do not pin a completed or canceled state. Linear can close an issue
  automatically, and such a move can carry a user's id.
- An import is recognised by its import record. Linear answers `null` when that
  record is no longer accessible, and the command cannot tell then.

| Field | Meaning |
|-------|---------|
| `format` | `linear-approval/1` |
| `workspace_id`, `issue_id`, `state_id`, `event_id`, `actor_id` | the pinned ids |
| `ticket` | the issue's current key, reported and not matched |
| `event_at`, `expires_at`, `read_at` | when the issue was moved, when the approval ends and when the read finished |
| `events_read` | the number of events in the complete history |
| `history_digest` | SHA-256 of the ids, times, states and actors of every event; the same history gives the same value |
| `digest` | SHA-256 of the other fields as canonical JSON (sorted keys, no whitespace) |

A refusal prints `{"error": <reason>, "message": ...}` with fixed text that holds
nothing Linear answered.

| Exit | `review approval` |
|------|-------------------|
| 0 | the approval holds |
| 1 | refused: `expired`, `wrong_workspace`, `wrong_issue`, `trashed`, `archived`, `event_repeated`, `event_out_of_order`, `event_missing`, `history_broken`, `wrong_state`, `team_moved`, `imported`, `not_a_person`, `wrong_actor`, `actor_mismatch`, `actor_inactive` or `moved_out` |
| 3 | `invalid_request` |
| 4 | the history was not read: `read_failed`, `history_truncated`, `changed_during_read`, or `tracker` when there is no credential |

After `changed_during_read` run the command again. See
[FR-096](../spec/functional/FR-096-linear-approval-evidence.md) for each reason.

## ix-board review gate

Refuse a shell command that merges a pull request whose review record does not
allow it. It is made to run as a Claude Code `PreToolUse` hook on the `Bash`
tool.

```bash
ix-board review gate --pack path/to/pack \
  --command 'gh pr merge 42 -R example-org/example-repo --squash --match-head-commit <full sha>'
```

Without `--command` it reads the hook event on standard input. It then does one
of three things:

| The command | Result |
|-------------|--------|
| does not mention a merge | allowed at once, without reading the pack or the network |
| is a merge in the plain form | judged as `review merge-ready` does |
| mentions a merge in any other way | refused, with the plain form to use |

A command mentions a merge when, with quotes, backslashes and line continuations
removed, it has the word `gh` and one of the word `merge`, the text `/merge` or a
GitHub merge mutation. That also refuses a command that only speaks of one, such
as a search, a commit message, or `git merge` in one command with `gh`. Run the
parts apart.

The plain form is:

```text
gh pr merge <N> -R <owner>/<repo> [--squash | --merge | --rebase] [--admin] --match-head-commit <full sha>
```

It stands alone or is the last step of an `&&` chain of plain commands, and may
follow `NAME=value` words. Write each value out: nothing on the line may be
quoted, expanded, redirected or piped. `--auto` is refused, because it merges
later at a head nobody judged.

The sha must be the pull request's current head. The review records of every
ticket that names the pull request are judged. The required methods are those of
the pack and of the repository's assurance profiles at that head.

The gate refuses when it cannot tell: no pack, an unreadable event, pull request,
assurance profile or record, or no answer within `--timeout` (default `45s`).

| Input | Flag | Environment | Default |
|-------|------|-------------|---------|
| Rule pack directory | `--pack` | `IX_BOARD_FLOW_PACK` | none, which refuses |
| Mode, `enforce` or `report-only` | `--mode` | `IX_BOARD_MERGE_GATE` | `enforce` |
| Checkout where `final-fix` diffs are measured | `--repo-dir` | none | the working directory |

It prints one line per reason on standard error. Exit status is 0 when the
command is allowed and 2 when it is refused, which makes Claude Code block the
tool call. In `report-only` mode it prints the same lines and exits 0.

### What it does not see

The gate guards the direct path only. It does not see a merge whose words come
from variables, expansions or escape codes, an alias defined elsewhere, a script,
another program or tool, or the web page. It is not a security boundary, and a
command it allowed is no proof that a merge was reviewed.

[`flow check`](#ix-board-flow-check) gives that proof when its pack has a rule
that ties a merge to its review, such as `MergeNeedsReview`. It reads the merged
head and the review records whatever path the merge took, for the program's
repositories and the period asked for. It does not judge methods that only an
assurance profile requires.

### Add the hook

The plugin does not activate this hook. To use it, merge
[the example](../plugin/hooks/merge-gate.example.json) into the `PreToolUse` list
of the `.claude/settings.local.json` of the project that merges, with the
absolute path of the pack. The example sets `IX_BOARD_MERGE_GATE=report-only`, so
it blocks nothing; remove that word to enforce.

- Install an `ix-board` that has `review gate` first. An older one exits 2 for
  the unknown command, which blocks every `Bash` call, in `report-only` mode too.
- Keep the hook's `timeout` above `--timeout`. Claude Code runs the command when
  a hook times out, so the gate must answer first.
- Leave `--repo-dir` out of a hook that serves several repositories. A checkout
  of another repository than the pull request's is refused.

## ix-board flow check

Report which open and recently merged changes of a program break a rule of a
declared rule pack.

```bash
ix-board flow check --program PROG --pack path/to/pack
ix-board --json flow check --program PROG --merged-within 72h
```

The rules, their titles and their limits come from the pack. `ix-board` reads
the facts from GitHub, Linear and the relay, and the `fsl` binary answers each
rule. A rule that needs a fact that was not read is listed as "could not tell"
with the reason. It is never counted as holding.

A pack has format `flow-rule-pack/2`; a `flow-rule-pack/1` pack is refused. An
operation names the events that make it in `on`: a kind `<source>.<kind>`, or
`{event, payload}` with a value or a list of values, and `returns_to_previous`
marks a move back to the state held before a block. `late_discovery` lists the
single moves made when a fact is seen after the state it follows: the
operation, `from` states, `to` state, `when`, `on` events and `sets`.

| Input | Flag | Environment | Default |
|-------|------|-------------|---------|
| Rule pack directory | `--pack` | `IX_BOARD_FLOW_PACK` | none |
| `fsl` binary | `--fsl` | `IX_BOARD_FSL` | `fsl` on `PATH` |

Changes merged within `--merged-within` (default `24h`) are checked too. A rule
that gives a merged change longer than this window can never be shown broken:
use a window longer than the rule's limit.

A pack can name the fact that says when a change entered its state
(`states.entered_as`) and, per state, the times it is read from
(`entered_from`). The latest of those times is the start.
A state without `entered_from` has no recorded start, and the fact is null.

The JSON report has format `flow-check/1`:

| Field | Holds |
|-------|-------|
| `rules` | Per rule: title, limit, and how many changes hold, break or could not be told |
| `findings` | Per broken rule: subject (the change), URL, tickets, title, limit, the operands FSL compared, and each fact with its value, source and read time |
| `cannot_tell` | Per rule that could not be told: subject, the missing facts with their reasons, and FSL's cause |
| `subjects` | Every change with all its facts and missing facts |
| `unavailable` | Sources that were not read. Linear tickets are listed here when only an expired cached copy was available; the copy is not used. |

[FR-071](../spec/functional/FR-071-flow-check.md) states how each fact is
derived.

When the pack has `required_reviews`, `review_recorded` is true only when every
method in it has a record for the current head. The fact's `detail` names the
methods without one. `flow check` does not read assurance profiles, so it does not
see methods that only a profile requires.

Only records written by `ix-board review post` count as reviews. A change whose
review was posted as a plain comment is reported as not reviewed.

Exit status is 0 when every rule holds and every source was read, 1 when a rule
is broken or could not be told or a source was not read, 3 when the pack, the
program or the `fsl` binary is missing or invalid, and 4 when an `fsl` run
failed, no repository could be read or the log could not be written.

## ix-board flow replay

Run the pack's rules on its recorded cases and compare each result with the one
the case expects.

```bash
ix-board flow replay --pack path/to/pack --fsl path/to/fsl
```

It prints each case and rule with the expected and actual result, then the
totals. Exit status is 0 when every result matched and 1 when one differs; 3 and
4 are as for `flow check`. The JSON report has format `flow-replay/1`.

## ix-board schedule reviews

Say which scheduled reviews are done, due or overdue, from the review plans,
review results, corrective actions and rubrics in one directory of records (FR-079).

```bash
ix-board schedule reviews --records path/to/records --on 2026-12-24
```

For each plan and each record it covers it prints the last review, the next due
date (or why it is not known), the criteria the last review did not check, and
the open findings, marking those of a result that does not count. It also lists
corrective actions whose references to results do not resolve, follow-up rows
that name no earlier finding, and files it could not read. It holds no plan,
role or cadence: they are the records'. `--on` defaults to today (UTC). Exit
status is 0 when a plan was found and nothing is overdue, unknown, open, unresolved or unread, 1 otherwise,
and 3 when the directory or the date cannot be read. `--json` prints the report.

## ix-board schedule obligations

Read the Board disposition of a declared obligation instance (FR-1700).

```bash
ix-board schedule obligations --program FACTORY --instance INSTANCE
```

Use explicit files to replay archived obligations (FR-079).

```bash
ix-board schedule obligations --declared "Coordinator obligations.md" --actions actions.jsonl --role coordinator
```

`--declared` names the archived `## Obligations` table. Each action is one JSON line with `obligation` and an RFC 3339 `at`. The archived interval or clock-window rule is evaluated at `--at`, which defaults to now. Live mode reads the Board owner record rather than an action file.

## ix-board schedule record

Submit the original artifact for an exact duty instance under its owning authority.

```bash
ix-board schedule record --program FACTORY INSTANCE
ix-board schedule reconcile --program FACTORY --instance INSTANCE
```

Each live invocation resolves an authorized owner command and its original evidence. Reconcile advances an applicable step or reads its original result. A submission retains the original artifact time. For historical recording, supply `--actions FILE` and `--declared FILE` (or `IX_BOARD_OBLIGATIONS`). Historical and live modes use separate inputs.

## ix-board problem feature

```bash
ix-board problem feature status --program FACTORY --request REQUEST
ix-board problem feature reconcile --program FACTORY --request REQUEST
```

Read the current feature verification record or reconcile one authorized original decision. The request is the stable M01 WorkRequest identity. Board checks the exact delivery and assessment or rework linkage, and holds the step if its original evidence is missing.

## ix-board flow report

Print the pack's measures against their targets, the states where changes spent the
most time, and the standing of each owner, read from an observation log.

```bash
ix-board flow report --pack path/to/pack --log flow.jsonl
ix-board flow report --log flow.jsonl --from 2026-12-01T00:00:00Z --brief
ix-board flow report --log flow.jsonl --baseline-until 2026-12-15T00:00:00Z
```

The pack names a `measures_file` (`flow-measures/1`). Each measure has an `id`, a
`title` and a `kind` (`dwell_median` or `dwell_max` of a `state`, or
`violating_items` of a `rule`), and optionally an `owner`, a `source` and a
`target`, the most the reading may be. The command holds none of these: a measure
without an owner, source, target or reading is shown as incomplete with what it
lacks, and the brief and the exit status count it. The states no move of the pack's
lifecycle file leaves are not listed as bottlenecks. The pack's rules and states are
not copied.

| Flag | Meaning |
|------|---------|
| `--from` | leave out readings before this RFC 3339 time |
| `--baseline-until` | report on the readings from this time and compare each measure with the readings before it (the improvement run) |
| `--brief` | only measures out of range or incomplete, the three slowest states and the owners that have such a measure |

Exit 0 when every measure is in range and complete, 1 when one is not, 3 when the
pack is missing or invalid, 4 when the log cannot be read or has no reading in the
window. With `--json` the report is one `flow-report/1` object.
[FR-077](../spec/functional/FR-077-flow-report.md) gives the rules.

## ix-board flow ticket-report

Print each ticket's time per stage, builds, review rounds and tokens by role and
model. Each figure is read from its own record; one with no record prints `not
recorded` and why.

```bash
ix-board flow ticket-report --ticket SWM-1078 \
  --log flow.jsonl --lifecycle change --change SWM-1078=example-org/example-repo#42 \
  --builds ~/.ix/locked-build/state/builds.jsonl \
  --tokens collector-state.json --live-since 7d --reviews
```

| Flag | Meaning |
|------|---------|
| `--ticket` | the ticket; repeat for more |
| `--log`, `--lifecycle`, `--change TICKET=CHANGE` | stage time from an observation log; the log is by change, so each ticket names its changes |
| `--change-pack` | the lifecycle that says which stages are working and which are waiting |
| `--builds` | ix-build's `builds.jsonl`: count, queue wait, run time, failures, wait causes, hosts; repeat it for each host, a request in two files counts once, and an unreadable file is named while the others are still used |
| `--tokens` | a collector state file whose live series and durable token records are read, a series counted once when it later expires; repeat it for each host, and an unreadable file is named while the others are still used |
| `--live-since` | also read this host's session files for that window: the live series, listed beside the durable records and not added to them |
| `--reviews` | read the review records on each ticket from Linear, and show beside them the distinct reviewed heads: the (pull request, head) pairs the records and their dispositions name, each counted once. For one change that is the `review_rounds` of the change pack's `ReviewRoundsWithinLimit` rule; a ticket with several pull requests shows the sum. `flow batch-report` shows the same; `flow round` does not |

With `--builds` the report also gives `build_sources`: the requests matched to an asked ticket and
those not, the latest record time of each host and of each file, and each file's modification
time. `flow batch-report` also shows a build submitted with a batch or a landing group as its ticket against
each member ticket, counted once in the matched total.

A builds or token source left out of `ticket-report` is read from where ix-build and ix-team-exporter
write it, and left out when that location holds no file. `batch-report` fills it as `flow round` does:
the `[flow]` key, else that location; a `[flow]` path that holds no file is unavailable.

Exit 0 when every source named was read, 1 when one was not, 4 when an argument is
invalid. With `--json` the report is one `flow-ticket-report/1` object.
[FR-084](../spec/functional/FR-084-flow-ticket-report.md) gives the rules.

### ix-board flow batch-report

```bash
ix-board flow batch-report --program P --change-pack DIR [--batch NAME] [--log FILE --change T=r#n] [--builds FILE]... [--tokens FILE]... [--reviews] [--json]
```

Per batch of the program's plan: its time (first member in work to last member ended), working and
waiting time, and by risk level the plan's time, builds, tokens and files next to the recorded
ones. A figure with no record prints `not recorded` and why. Record the files a change changed with
`ix-board plan radius set TICKET --actual-file PATH`. See
[FR-086](../spec/functional/FR-086-flow-measures.md).

### ix-board flow round

```bash
ix-board flow round --program P --store FILE [--record] [--intervene ACTION --owner WHO --measure M --level L --expect-fall N] [the sources of flow batch-report] [--json]
```

One improvement round of the program: time, builds, review rounds and findings by risk level with
the change since the previous stored round, the longest waits, the batches re-planned since, rule
changes proposed with the figures behind each, and whether each earlier proposal or re-plan
helped, did not, or is not yet measurable (fewer than 3 tickets finished since). Without
`--record` it only prints; with it the round is appended as one JSON line to `FILE`, and the next
round reads that file. Nothing edits a rule. `--json` is the `flow-round/1` record.

`--intervene ACTION --owner WHO --measure M --level L --expect-fall N` records one intervention:
the action, its owner, the measure's figure at that level now as the baseline, and the fall in the
mean it is expected to bring. A later round judges it helped when the mean fell by at least `N`,
did not when it fell less, and prints `insufficient evidence` while fewer than 3 tickets have
finished since.

A source the command line leaves out is read from `[flow]` of `~/.config/ix-board/config.toml`:
`log`, `builds`, `tokens`, and `pack` for the change pack, with `{program}` in a value standing for
the program. Without a key, `builds` is `~/.ix/ix-build/state/builds.jsonl` and `tokens` is
`~/.local/state/ix-team-exporter/session-cost.json`. `hosts = ["titan", "luna"]` names other
hosts: the round fetches each one's `builds.jsonl`, token state and token records over SSH into
`~/.cache/ix-board/hosts/<host>/` and reads them too, unless both `--builds` and `--tokens` are
given. A ticket is finished when the plan holds it
in a final state or its stays reach one, so a change merged outside the plan counts. See
[FR-087](../spec/functional/FR-087-flow-round.md).

### ix-board flow metrics

```bash
ix-board flow metrics --program P --store FILE [--record] [--at TIME] [--change-pack DIR] [--builds FILE]... [--tokens FILE]... [--json]
```

The program's general metrics over the last window, each beside the program's own baseline and its
limit. `metrics.json` of the change pack (`--change-pack`, or `[flow] pack`) declares them, with the
window, the tolerance and how long a better level is held before the limit moves to it. The first
recorded figure of a metric is its baseline. The limit starts there and only moves in the better
direction. A figure beyond the limit by more than the tolerance is printed as `WORSE` with the time it
began, and the exit status is 1. A figure with too few tickets behind it, or with records that are not
whole, is printed `not recorded` with the reason and moves nothing.

Without `--record` it only prints; with it the reading is appended as one JSON line to `FILE`, and the
next reading takes the baseline and the limits from that file. To record how work went before, make
the first readings for past weeks with `--at`, oldest first and before the daily timer is on, since a
reading is always later than the last one. Print them without `--record` first: the first recorded
figure of a metric stays its baseline for as long as the file does.

```bash
for week in 2026-12-07 2026-12-14 2026-12-21; do
  ix-board flow metrics --program P --store FILE --record --at "${week}T00:00:00Z"
done
```

Three readings are of the landing queue: `queue_time`, `ejected_landings` and
`repeated_landing_tests`. They need `landed_batch_state` in `metrics.json`, the state of a landed
batch. `escaped_defects` reads the defect issues from Linear and covers the pull requests merged 14
days earlier than the window, so that a defect has had time to be found. It is `not recorded` until
each defect filed in that time names the pull request that introduced it with an `Introduced by`
attachment.

The sources the command line leaves out are found as for `flow round`. A ticket's course is read from
the plan's own moves, not from the observation log. `--json` is the
`flow-metrics-reading/1` record. See [FR-095](../spec/functional/FR-095-general-metrics.md).

## ix-board plan

Show and change the stored plan of a program: its changes, batches and landing
groups, their order, lanes and waits.

```bash
ix-board plan add TEAM-1 TEAM-2 TEAM-3 --repository example-org/example-repo
ix-board plan batch create parser-fixes TEAM-1 TEAM-2 TEAM-3 --lane host-a:demo:one
ix-board plan next --lane host-a:demo:one
ix-board plan move TEAM-1 <operation>
ix-board plan eject TEAM-3 --reason "waits for a decision"
ix-board plan show parser-fixes
```

The plan is kept in the program document in the relay, so every host sees the
same one. An `ix-board` older than this command cannot read a program document
that holds a plan. Upgrade every host before you add the first item.

Risk: an older `ix-board` calls a program document with a plan invalid and
suggests `program delete`. Following that advice deletes the program and its
plan, and the plan cannot be recovered. Do not delete a program on that advice;
upgrade the `ix-board` instead.

`plan` reads neither Linear nor GitHub. It does not check that a ticket exists,
and a move states what the caller did or saw.

| Command | Does |
|---------|------|
| `show [item]` | Prints the plan, or one item |
| `next [--lane <lane>]` | Prints what the lane takes next, then the rest of its queue and what waits |
| `add <ticket>… --repository <owner/name>` | Puts tickets in the plan |
| `batch create <name> <ticket>… [--lane <lane>] [--risk <level> --reason <text>]` | Groups changes into a batch; they may be of several repositories. `--risk` records that level on each member that has none, which a round reads |
| `batch add`, `batch remove <name> <ticket>…` | Changes the members of a batch |
| `batch split <name> --into <new> <ticket>…` | Moves members to a new batch |
| `batch merge <into> <from>` | Appends one batch to another |
| `batch waits-on <name> [<batch>…]`, `batch create … --waits-on <batch>` | Records the batches a batch waits on, replacing the list; none clears it. Waves are derived from these and from the dependencies of the batches' changes, and a wait that leads back to its batch is refused |
| `batch build <name> --purpose <text> [--target <target>]… [--request <id>]` | Records a build the batch needs, or the ix-build request once it was submitted |
| `batch verify <name> [--target <target>]… [--review-method <method>]… [--review-scope <text>] [--review-rounds <n>]` | Records how the batch is tested and reviewed |
| `queue` | Prints the merge queue: landing groups in landing order with their batches in merge order, the batches that wait to be put in a group, and every build with its state from `ix-build status` |
| `reconcile <item> <operation> --evidence <text> [--source <id>]` | Records one lifecycle move from the item's state or, when absent, a matching pack `late_discovery` whose `when` conditions the sources establish. The event is marked `reached_before_recording`. The same source id records nothing twice for the item. |
| `landing create <name> --repository <owner/name> [--lane <lane>]` | Creates a landing group |
| `landing add <group> <batch>` | Adds a batch to a landing group |
| `landing order <group>`, `order <item>` with `--before <item>`, `--after <item>`, `--first` or `--last` | Moves an item within its queue |
| `assign <item> <lane>`, `assign <item> --none` | Gives an item to a lane, or takes it back |
| `move <item> <operation> [--to <state>]` | Makes one move of the item's lifecycle |
| `hold <item> --reason <text> [--on <what>] [--operation <name>]` | Puts an item in a wait |
| `release <item>` | Ends the wait; the item returns to the state it left |
| `eject <item> --reason <text>` | Takes a member out of its batch or landing group; the rest go on |
| `controller` | Makes the moves the landing group pack declares due, and lists those it could not make |
| `radius set <ticket> [--depends-on <ticket>]… [--repo <owner/name>]… [--file <path>]… [--risk <level> --reason <text>] [--builds <n>] [--clear-depends-on] [--clear-repo] [--clear-files] [--actual-file <path>]…` | Records parts of a change's blast radius, and with `--actual-file` the files it changed, once its ticket closes; a list given replaces the recorded one, a clear flag empties it, parts not named stay |
| `radius show <ticket>` | Prints a change's blast radius and the earlier ones |

`plan show` also prints the waves (batches that may run together, and what each wave waits for; a batch in a cycle is listed as `CYCLE`, a dependency on a ticket the plan does not hold as `UNRESOLVED WAIT`). The packs declare the moves: `on_assign` makes an operation when an item is given to a lane, `observes` marks an operation that records what happened outside the plan, and `when` makes an operation due on observed facts. A move no pack declares is shown and never made.

### Batch analyses and unplanned tickets

```bash
ix-board plan --program DEMO batch demand B1 --lanes 2 --reason "Two independent changes" \
  --allow-incompatible-readers
ix-board plan --program DEMO batch analysis B1 dependencies \
  --inputs "tracker snapshot 2026-12-26T12:10:00Z" --evidence "TEAM-1#comment-42" \
  --finding "TEAM-2 needs the API contract" --owner api-lead \
  --next "Publish the revised schema" --reason "Consumer review" \
  --allow-incompatible-readers
ix-board plan --program DEMO show B1 --json
ix-board plan --program DEMO show --json
ix-board factory view --program DEMO --section timeline --planning-details --json
```

`batch demand` writes and every `batch analysis` pass require
`--allow-incompatible-readers` because older ix-board readers may refuse the
`batch.planning` fields. Check `program show --json` reader capabilities and
confirm the readers that may open this program handle that field first.
`batch demand --clear` removes demand and does not need the flag. Record each
pass separately as `dependencies`, `impact`, `staffing` or `estimate`.
The plan keeps the latest record per pass. Earlier entries retain their author,
recording time, evidence, inputs, findings and follow-up in the factory log.
Find them in `plan show --json` under `events` with command
`batch analysis archive`. Each archive event's `reason` contains the analysis
kind and complete record as JSON. The same report shows the write-encoded
document size and remaining bytes under `storage`. That size excludes legacy
inline events, which a plan write moves into the factory log. Analysis writes leave 8 KiB of the plan
allowance for lifecycle outcomes. Add `--partial` for unfinished work
or `--valid-until` with an RFC 3339 time for time-limited evidence. A completed
pass may identify a blocker. These records have no effect on dispatch eligibility.

For a program whose legacy inline history is absent, an operator can recover
events from a verified full `plan show --json` capture of an older revision.
Run `ix-board plan --program DEMO --revision 42 restore-history capture.json --expected-events 100`
with the current revision and the independently verified count of events in
the full capture. Recovery keeps the current plan and appends the
captured activities to the factory log, omitting activities already recorded.

Both reads expose `planning.batches[NAME].analyses` with `missing`, `partial`,
`done` or `stale` and the latest record. Membership changes affect every pass.
Waits and ticket dependencies affect dependencies. Scope, heads and risk affect
impact. Lane demand and ownership affect staffing. A changed blast radius
affects the estimate. Expiry also makes a record stale. Recheck external
evidence when its revision changes and record the new pass.

`lanes.requested` is a count. Use `batch demand B1 --clear --reason TEXT`
to withdraw it. Zero is distinct from unknown. `assigned` lists distinct
plan lanes and `observed` lists distinct lanes with recent linked turns and
their timestamps. A missing source, gap, stale log or absent turn yields
`observed: null` with an explanation. An assignment alone proves no work.

Full `plan show` and the live opt-in factory view include
`planning.unplanned.tickets` for open scope tickets and loose changes outside
open batches. The local tracker cache supplies titles and states with its fetch
time and stale flag. An unavailable cache leaves the stored loose changes
visible and tracker coverage unknown. These reads make no tracker requests.
The live extension cannot be combined with `--at` or `--known-at`. Existing
factory readers can omit the flag to keep their original contract.

### Blast radius and risk

Record what a change reaches before it is coded:

```bash
ix-board plan radius set TEAM-1 --depends-on TEAM-0 --repo example-org/example-repo \
  --file src/parser.rs --risk high --reason "changes a stored format" --builds 3
```

`--risk` must name a level of the change pack's risk record (`risk_file` in its
`pack.json`); `ix-board` knows no level by name. Each `radius set` adds an event
to the factory log with the radius before in `from` and after in `to`, so the
planned radius can be compared with what the change turned out to touch.
`--actual-file <path>` (repeatable, replacing the list) records the files the change
changed when its ticket closes; `flow batch-report` sets them beside the planned files.
`plan show` prints each change's radius, and a change that is not finished and
has none as `not recorded; needs blast radius before coding` (in JSON, under
`radius_not_recorded`).

A program document with a radius, or a batch with changes in several
repositories, cannot be read by an older `ix-board`. Upgrade every host before
the first `radius set`.

A dependency that leads back to the change, directly or through recorded
dependencies, is refused and the chain is named.

The radius also stores, each only once given: `--size name=N` and
`--complexity name=true|false` (repeatable, by the names the risk record
declares under `size_inputs` and `complexity_factors`), `--consequence <text>`,
`--estimate-time LIKELY,HIGH` (seconds) and `--estimate-tokens LIKELY,HIGH`,
`--clear-estimate`, and `--actual-time S` and `--actual-tokens N` when the
ticket closes. `ix-board` computes no estimate; a radius without one shows
`no basis`.

A batch may hold changes of several repositories. Its `repository` is that of
its first member, and it lists the others under `other_repositories`; both
follow every change of its members. A landing group lands in one repository and takes no such
batch.

### Deliverables, needs, milestones and targets

A plan can say what each ticket delivers and what it needs, for any kind of work.
Write the records in one file and apply them together:

```json
{
  "deliverables": [
    {"name": "import", "title": "Import service", "done_when": "a file is read and written back"}
  ],
  "delivers": [
    {"ticket": "TEAM-1", "deliverable": "import", "part": "reader"},
    {"ticket": "TEAM-2", "deliverable": "import", "part": "writer"}
  ],
  "needs": [
    {"ticket": "TEAM-3", "deliverable": "import", "part": "reader", "reason": "it shows the file"}
  ],
  "milestones": [
    {"name": "first", "title": "First wave closed", "contents": [{"deliverable": "import"}],
     "opens": [{"batch": "B2"}], "release": {"version": "1.4", "ticket": "TEAM-9"}}
  ],
  "targets": [
    {"name": "fair", "title": "Trade fair", "on": {"milestone": "first"}, "by": "2027-03-01T17:00:00Z"}
  ]
}
```

```bash
ix-board plan delivery apply records.json
ix-board plan delivery deliver TEAM-4 import/writer
ix-board plan delivery need TEAM-5 import --level agreed --because "it prints the same fields"
ix-board plan delivery mark import --level agreed --evidence "decision 7"
ix-board plan delivery show 1.4
```

An entry with the key of a recorded one replaces it. `remove` in the file, or `--remove`
on `deliver` and `need`, takes one out.

A deliverable is `agreed`, then `in_place`, then `proven`. It is in place when every ticket
that delivers it at that level is done. A ticket can also deliver the agreement or the proof.
Where no ticket does, `mark` records it. Whoever made a thing cannot mark it proven.

`plan next` withholds a ticket until each of its needs is met, and work that a milestone
`opens` until the milestone is reached. A ticket with needs of its own follows those and not
the milestone, so it can start earlier. A place in a later wave holds nothing by itself, and
neither does a target. A milestone may open a ticket, a batch or a delivery wave of any
project of the program.

`plan delivery show` prints releases, milestones, targets, deliverables and tickets, or what is
left of the one you name. Only started work that cannot go on is `blocked`; work that waits
its turn is `queued`. `ix-board factory view --section delivery --json` gives the same report
at an earlier time with `--at`, with the finish ranges and target chances of the newest
forecast that `factory forecast --issue` saved for this plan revision. Upgrade every host
that reads the forecast history before the first such forecast; an older ix-board refuses it.
See [FR-100](../spec/functional/FR-100-forecast-what-is-delivered.md),
[FR-097](../spec/functional/FR-097-deliverables-needs-milestones-targets.md),
[FR-098](../spec/functional/FR-098-release-work-by-needs-and-milestones.md) and
[FR-099](../spec/functional/FR-099-what-is-left.md).

A forecast corrects itself by the error of earlier ones: once ten items with a similar lead time have
finished or are long overdue, it moves and widens its dates by what was off. `uncorrected` keeps the dates
before that, and `track` says for each lead time how many earlier ranges held. See
[FR-103](../spec/functional/FR-103-correct-forecasts.md).

`factory forecast --compare question.json` puts the finish of one milestone, release, deliverable
or target beside its finish with more capacity or in another order. It says how many more workers,
build machines and reviewers help, and issues nothing. `--json` prints `forecast-comparison/1`. See
[FR-101](../spec/functional/FR-101-compare-plans.md).

```json
{
  "about": {"milestone": "first"},
  "plans": [
    {"name": "Two more workers", "add": {"workers": 2}},
    {"name": "One more of each", "add": {"workers": 1, "build_machines": 1, "reviewers": 1}},
    {"name": "Import first", "order": ["TEAM-2", "TEAM-1"]}
  ]
}
```

Recording what a ticket delivers needs `--change-pack`. Where its lifecycle has several final
states, the pack has to mark the operation that cancels, as in `"cancel": {"cancels": true}`, so that
a cancelled ticket does not count as done.

A program document with these records cannot be read by an older `ix-board`. Upgrade every
host before the first one.

### Where states and limits come from

`ix-board` holds no state, move or limit of its own. Each kind of item has a
rule pack whose `lifecycle_file` declares its states and moves. Name each pack
that a command needs; `show` needs none.

| Input | Flag | Environment | Default |
|-------|------|-------------|---------|
| Pack of changes | `--change-pack` | `IX_BOARD_PLAN_CHANGE_PACK` | none |
| Pack of batches | `--batch-pack` | `IX_BOARD_PLAN_BATCH_PACK` | none |
| Pack of landing groups | `--landing-pack` | `IX_BOARD_PLAN_LANDING_PACK` | none |
| `fsl` binary, which checks the limits | `--fsl` | `IX_BOARD_FSL` | `fsl` on `PATH` |

A move the lifecycle does not declare from the item's state is refused, naming
the lifecycle. A command that would break a rule with a limit, such as the size
of a batch, is refused, naming the limit, its amount and where it is declared.

A guard of a landing group move is checked when the pack of landing groups
declares the operation under `operations`: the pack names the yes-or-no facts the
operation `sets`, and the guard runs on the facts as they are after the move. A
broken guard, or one that cannot be told, refuses the move. A change moved by
hand is checked the same way when the pack of changes declares the operation,
on the facts the plan gives of the ticket, what the operation sets and, when the
guard reads more, the facts GitHub and the tracker give. A batch moved by hand is checked on
the facts its members' sources give and the facts its operations set. A batch is not moved
by hand out of the way its landing group moves it: `plan move <batch> land` is refused while
a group holds the batch, and `plan move <group> land` makes it. For any other move
that has a guard the output and the history say `GUARD NOT CHECKED` with its
name. Check it yourself before such a move.

`base_is_main` is not stored: it compares the main head a landing group recorded when it
was closed with the head of the repository's main branch now, read from GitHub. A group
that main has passed breaks the rule, and a main that cannot be read leaves the rule
untold, so `land` is refused. Closing or rebuilding a group records the head and is
refused when main cannot be read.

`plan controller` makes the moves the packs declare due. It forms a batch of the ready
changes of a repository (`formation` of the batch pack) and a landing group of the
batches that wait to land (`formation` of the landing group pack); it closes a landing
group whose rule is broken or whose `when` facts hold and prints the main head and
batches of the test it asks for as `TEST ASKED` lines (and under `requests` in JSON),
repeated on every run while the group waits for its result; and it makes the moves of a
change that its sources say are due. It closes the ticket of a merged change in the tracker
(`closes_ticket` of the change pack) when a pull request of it says `Closes`, `Fixes` or `Resolves`
before the identifier in the same sentence without negating it (`Refs` does not close it), and
submits the build a landing group waits for by running the command the landing pack declares as
`asks` (`{program}`, `{group}`, `{repository}`, `{base}`, `{group_head}` (the recorded main head,
a commit that exists before the build is asked for) and `{members}` are replaced; `{member_tickets}`
and `{member_heads}` as whole arguments become `--ticket <KEY>` and `--head <KEY>=<commit>` for each
member ticket with an open pull request in the group's repository), once for
each recorded main head. On each later run it reads the build back with the `reads` command the
pack declares (`{submitted}` is the id the ask printed): a build whose first line starts with
`failed` is printed as a `TEST BUILD FAILED` line, and under `requests` in JSON, on every run while
the group waits, and is not submitted again. `ix-board plan build-state <request>` is that command
for ix-build: it prints the request's state from `ix-build status`, `failed` first when the build
ended without passing.
`ix-board plan landing test <group> [-- <program> <args>...]` is the build the kb pack asks for: it
clones the group's repository with `gh`, merges the open pull requests of its batches onto the
recorded main head in order in a scratch checkout, runs the gate (default `make test`, refused when
the repository has no `test` target; the program and arguments after `--`) and records `pass_test`
or `fail_test` for the head and state it ran on, and exits 1 after recording a failure; a pull request that does not merge fails the test
and is named.
A ticket's facts are those every one of its pull requests gives alike. A batch joins a
landing group only while its pull requests are at the heads recorded when its test passed
(`records_head`); a push keeps it out until the test passes again. A group or batch the
controller forms takes the first free name, and a group no batch joined is not kept.
`--merged-within` sets how
far back merged pull requests are read (default 168h). Moves it could not make are listed
as `NOT MADE` with the reason. A run that makes no move writes nothing. An operation
without `when` or `when_broken` needs judgement and is never made by it. Run it on a
schedule with a cadence job of kind `plan_controller`, whose command is
`["plan", "--program", "<program>", "<pack flags>", "controller"]`.

The repository ships a systemd user timer that runs it every five minutes, without a cadence
manifest. Write the pack settings into `~/.config/ix-board/plan-controller.env`, one
`NAME=value` per line (`IX_BOARD_PLAN_CHANGE_PACK`, `IX_BOARD_PLAN_BATCH_PACK`,
`IX_BOARD_PLAN_LANDING_PACK`, `IX_BOARD_FLOW_PACK`, `IX_BOARD_FSL`), then install it:

```bash
make install-plan-controller PROGRAM=<program>
```

It copies `deploy/systemd-user/ix-board-plan-controller@.{service,timer}` to
`~/.config/systemd/user/` and enables `ix-board-plan-controller@<program>.timer`.

The repository also ships a daily timer that records a flow round, `ix-board flow round --program <program> --store ~/.local/state/ix-board/flow-round-<program>.jsonl --record`, with no wrapper. It reads
the log, the change pack (`[flow] pack`) and the hosts from `[flow]` of `~/.config/ix-board/config.toml`, so set
them there first. Once a day is enough, since `builds.jsonl` is refreshed daily:

```bash
make install-flow-round PROGRAM=<program>
```

It copies `deploy/systemd-user/ix-board-flow-round@.{service,timer}` to `~/.config/systemd/user/` and enables
`ix-board-flow-round@<program>.timer`.

A second daily timer records the program's general metrics, `ix-board flow metrics --program <program> --store ~/.local/state/ix-board/flow-metrics-<program>.jsonl --record`,
from the same `[flow]` settings. Its service is left failed when a metric is worse than its limit or a
source was not read:

```bash
make install-flow-metrics PROGRAM=<program>
```

The members of a batch or landing group change freely while it is in its start
state. After that they change only by an operation its lifecycle declares, which
the command makes. Such operations, and `assign`, are not made with `plan move`.

### Order

`plan next` offers the lane's own items first, then items without a lane. Within
those it goes from landing groups to batches to changes, from the state furthest
along to the first, and then by the plan order. A batch is offered as one unit.
An item that waits is listed with its reason and never offered. A change whose
last batch ended is never offered either: it is listed as `left out`, with the
batch and its final state. A change is judged by the batch of the last batch
command that put it in or took it out: one that went on to a later batch, or was
removed or ejected from it, is offered again. An ended landing group leaves out
nothing, because its batches may still land.

By the blast radius, `plan next` also lists as `withheld`, and does not offer:

- an item whose change depends on a ticket the plan holds that is not finished
  (a ticket the plan does not hold is not judged);
- an item without a lane that changes a file, in a repository both change, that
  an item in progress (not finished, with a lane or in a live landing group)
  changes, or that an item offered before it changes.

Two batches that share a file are offered one at a time; two that share none are
offered together.

### Writes and output

Each command is one write. It is checked again when another writer changed the
program meanwhile. With `--revision <n>` it is refused unless the program is at
that revision. A refused command writes nothing.

With `--json` a change prints `plan-change/1` with the new `revision`, the
`events` it recorded and the limit rules it `cannot_tell`. `show` prints
`plan-show/1` and `next` prints `plan-next/1` with `queue` and `waiting`. An
error is an object with `error`, a stable code, and `message`.

Exit status is 0 when done, 1 when `plan landing test` recorded a failed test, 2 when the command is refused, 3 for an unknown
item or program, a missing or malformed pack or a missing `fsl`, and 4 when the
relay or a rule run failed.
[FR-075](../spec/functional/FR-075-stored-plan.md) states every rule.

## ix-board factory

Every host reads and appends to one `factory-event/1` stream per program in the relay. Each event id retains its first payload. The relay reports a new fact, a duplicate or a conflict.

Plan commands and `fleet assign` commit the document revision and its events together. ix-board watches the program and stream keys, checks the revision and event ids, then commits with Redis MULTI/EXEC. A refusal leaves both unchanged. If the reply is lost, read the revision and log to see whether the step committed. An event over 64 KiB, a time outside RFC 3339 or an id already present refuses the entire step. Document-only edits use the relay's revision check. `program delete` removes the stream and document together. When the relay is down, factory commands exit 4.

```bash
ix-board factory ingest --program P [--source build|review|token|repo|tracker|lane|controller] [--since 7d] [--build-events FILE] [--build-records FILE] [--host-capacity FILE] [--token-state FILE] [--lane-ledger FILE] [--controller-records FILE]
ix-board factory log --program P [--source NAME]
ix-board factory advance --program P [--change-pack DIR] [--batch-pack DIR] [--landing-pack DIR]
ix-board factory replay --program P [--at TIME] [--known-at TIME] --change-pack DIR --batch-pack DIR --landing-pack DIR [--build-pack DIR] [--review-pack DIR] [--forecast-pack DIR] [--intervention-pack DIR]
```

`ingest` reads each host's ix-build build records and token records, plus review and disposition comments on tickets in the program plan. `--source` selects one source family; build reads the durable `builds.jsonl` records, plus available build events and host capacity. Explicit build file flags select only those named files. A fact whose id is in the log with the same payload is dropped; the same id with another payload gives a `source_conflict` event and leaves the first. A source that cannot be read gives one `source_gap` event, and one `source_resumed` when it is read again. `replay` reads the packs of a build, review, forecast and intervention from the flags above or `IX_BOARD_FACTORY_BUILD_PACK`, `IX_BOARD_FACTORY_REVIEW_PACK`, `IX_BOARD_FACTORY_FORECAST_PACK` and `IX_BOARD_FACTORY_INTERVENTION_PACK`. `replay` prints `factory-replay/1` JSON: the state of every change, batch, landing group, build, review, forecast and intervention, the moves made, the events that made none with their codes, late events, unapplied plan events and findings. The states, moves, triggers and guards come from the rule packs; the same log gives the same bytes.

Repeat `--source` to combine sources. For programs with a lane roster, `lane` reads relay activity for roster addresses on this host (`IX_BOARD_HOST`, otherwise the short hostname). Retained stop hooks supply turn ends and idle hooks supply quiet observations, dated by relay server time. A missing hook supplies no evidence. `--lane-ledger FILE`, then `IX_BOARD_LEDGER_PATH`, then an existing default fleet ledger supplies sent assignments from this host's read-only `assignment_history`. Only tickets in the program's plan or explicit ticket scope are included. Ingest on each lane host. An explicitly selected unreadable ledger or activity stream opens a lane source gap.

Set `IX_BOARD_FACTORY_CONTROLLER_RECORDS` to the same shared append-only JSONL path for `plan controller` and `factory ingest` to enable `controller` by default. The controller records program-scoped `controller-observation/1` facts, including a read of the observed merged pull request's merge commit via `gh`. Without this opt-in it writes no observation file. `--controller-records FILE` overrides the path on ingest only. An explicit `--source controller` with no readable file records a source gap. Ingest only reads this file and never runs the controller.

`advance` is off by default. It requires the program document’s `[factory]` setting `advance = true` and a pack for every kind in the plan. It accepts the same pack flags as `replay`. It checks the packs’ cases before recording missing moves in one revision. A second run with the same evidence writes nothing. Exit 2 indicates a disabled program, a failed case or a refused move.

Exit status is 0 when done, 1 when a source was not read, 3 for an unknown program, source, pack or lifecycle, and 4 when the log or a source file cannot be read or written or a line was refused. FR-088 and FR-089 state every rule.

### Timing and rotation

Time a normal view and record its program revision, event count and selected sections. If three consecutive warm views take over five seconds, rotate the host's append-only build and token input files at the next weekly boundary using the producer's own rollover. Keep the current file and at least seven full days of inputs available for backfill. Preserve older segments with their original ids and timestamps. Check that the same replay cut gives identical bytes before retiring a segment from the input directory.

The relay program stream is the replay history. Keep it intact across input rotations. A slow view reads that stream even after host file rotation. Use a fixed `--at` and `--known-at` to compare timings and output across builds.

## ix-board problem report

```text
Report a broken tool, credential or host, or tool output that contradicts an artifact

Usage: ix-board problem report [OPTIONS] --kind <KIND> --tool <TOOL> --invocation <INVOCATION> --expected <EXPECTED> --actual <ACTUAL> --symptom <SYMPTOM>

Options:
      --kind <KIND>              What is broken [possible values: tool, credential, host, contradiction]
      --tool <TOOL>              The tool, credential or host, such as ix-build or a host name
      --invocation <INVOCATION>  The exact invocation that showed the problem, with no credential value in it
      --expected <EXPECTED>      The expected result
      --actual <ACTUAL>          The actual result, with no credential value in it
      --symptom <SYMPTOM>        A short stable phrase for the problem, with no timestamp, id or path that changes between occurrences
      --program <PROGRAM>        Registered program; the caller's program by default
      --json                     Emit machine-readable JSON on stdout instead of human-readable text
  -h, --help                     Print help (see more with '--help')
```

Any lane calls it when a tool, credential or host is broken, or when tool output
contradicts a ticket, PR, spec or file:

```bash
ix-board problem report --kind tool --tool ix-build \
  --invocation "ix-build run -- cargo check" \
  --expected "the build is admitted" \
  --actual "queue paused at 12:00:01 (request 7)" --symptom "queue paused"
```

The ticket goes to the program's feedback project, set with
`ix-board program set P --feedback-project <name>`, on the project's only team, or, when the project has several teams, on the one whose
key is the program's `linear_team`; several teams without that one refuse the report. The dedup key is the kind, the tool and the
symptom, without case or extra spaces; the actual result does not count, so pick a
symptom that stays the same from one occurrence to the next. While a ticket with that key is open,
a report adds a comment to the oldest one (`linked`) instead of filing another
(`filed`). Each report then appends a `problem_report` row to the fleet ledger,
read with `fleet ledger query note_rows --kind problem_report`. The command
sends no relay message.

The invocation, expected and actual results go into the ticket and the ledger as
given. Never paste a credential value, token or key; for `--kind credential` name
the credential and where it is configured, not its value.

| Exit | Meaning |
|------|---------|
| 0 | filed or linked, ledger row written |
| 2 | the program sets no feedback project; nothing filed |
| 3 | invalid input, or no team can be chosen in the feedback project; nothing filed |
| 4 | tracker failure; nothing filed |
| 5 | filed or linked, ledger row not written; the message names the ticket |

## ix-board lead

### Inspect all program leads

`ix-board lead list --program QSL` returns JSON for the registered roster in
host and address order. The command can refresh Linear and read live fleet
evidence. It does not assign tickets, claim reminders or send messages.

Each lead has an ordered `tickets` array, role, worker observations and recent
recovery decisions for this assignment. Read `session` and `execution` together.
An idle lead can own an open PR, a review or an entire integration queue.
`assignment` and `responsibility` report the work separately. `ACTIONABLE`
requires a current duty and a closed turn with no pending input. It is a hint to
inspect the lead. Recovery still rechecks its own safeguards before sending.

`primary` identifies the displayed ticket. Only an actionable lead has a
`next` ticket. The progress clock names the latest observed commit, PR opening
or merge, ticket completion or build finish during this assignment. A build
finish records activity regardless of its outcome.

`state_since_ms` tracks the current session turn or its close.
`progress_at_ms` dates the milestone named by `progress_source`.
A missing clock stays null. A long build alone does not make a lead overdue.
If `evidence_complete` is false, inspect the leads whose own `evidence_complete`
is false and their evidence gaps before making decisions. Only this program's
lanes count. The display retains a row even for a missing session.

Recovery rechecks Linear comments on eligible lead checks and idle watcher
reconciliation. A comment alone does not trigger a push. Stop and fleet reads
can reuse verified evidence for up to 60 seconds. To monitor a whole train,
bind an integrator with `--request train-queue` on the started queue ticket
and omit `--pr`. Existing single-PR bindings stay on their selected PR.

### Check a single lead

Use this guard on an explicitly selected code-lead lane. The check allows
12 seconds for remote diagnosis. Stop uses a four-second local budget. Each reads
one program, the last complete local tracker snapshot and one verified
`agent-msg work` snapshot. No Linear refresh or fleet scan runs in the hook.

```text
ix-board lead check --program P --lane host:workspace:tab
ix-board lead stop --program P --lane host:workspace:tab
ix-board lead stop --program P --lane host:workspace:tab --enforce
```

The check reports assigned IDs, scope write time, ticket counts, occupied slots,
role, action, subject and evidence gaps. `CONTINUE` names one ticket in `next`.
On macOS, an ordinary local Codex check can report the verified assignment and
native activity while role policy is unavailable. `native_role_policy: unsupported`
keeps the check at `UNKNOWN` unless a pause is verified. The observation makes no
tracker request, leaves tracker counts unknown and carries no next duty,
candidates or wake authority. A registered lane without a Relay assignment
reports an empty assignment with no scope timestamp or worker occupancy.
A full lane can still resolve findings. A completed ticket can still need cleanup.
`PAUSED`, `FULL`, `AVAILABLE`, `IN_FLIGHT`, `COMPLETE` and `NO_START` yield no recommendation.
`UNASSIGNED` means the lane has no scope. `BLOCKED` lists known external
dependencies when all remaining work depends on them.
`UNKNOWN` means evidence is missing or contradictory. An independent candidate
can still proceed when a gap affects only another ticket.

`candidates` lists currently supported duties in priority order. After a wake,
match the named ticket in this list and verify its action and subject against
current evidence. Stop if it is absent, paused or withdrawn. A true
`already_prompted` means the reminder was claimed, not that the duty was
completed. `next` selects the first duty without a claim. `ALREADY_PROMPTED`
means no new reminder is due. If reminder history cannot be read, the status
is `UNKNOWN`, the claim flags are null and there is no recommendation.

The tracker snapshot must be at most five minutes old and the verified relay
snapshot at most ten seconds old. Each active worker consumes a slot. A
Started ticket prevents a duplicate start without reserving a worker slot.

Sandboxed commands can refresh a private temporary cache when the platform
cache is read-only. When the platform cache is writable, `lead check` and
`lead stop` also check that private cache for a newer snapshot from the same
Linear source. If the snapshots disagree at the same timestamp, the lead
guard reports `UNKNOWN` and allows the turn to end. Setting
`IX_BOARD_CACHE_PATH` limits both commands to that database. Stop never
refreshes Linear.

### Inspect native workers

Read `worker_reconciliation` on the lead report or fleet continuation. Each
entry gives a ticket when known, a worker digest, the outcome and a reason.
The check reads the harness even with zero worker reports. Stop checks only
the local session. A fresh, complete sample can retire historical reports
that have no current child. The view includes up to 32 retirement diagnostics.
It leaves relay records intact. Leads do not register or remove workers.

The probe checks structured tool directories for the current assignment.
The linked Git worktree directory and branch must identify the same single
ticket. An active child without a unique in-scope binding has no safe
dispatch recommendation. Missing or partial lifecycle evidence yields
`UNKNOWN`. Check the parent session and probe coverage when this persists.

A `completed` worker may still have a result to check. A `stopped` worker
provides no successful result. Neither closes the ticket. An unresolved
stale or closed worker prevents new starts and reminders on that ticket.
An unresolved worker outside scope prevents all reminders.

### Interpret the recommended action

| Action | What the lead checks |
|---|---|
| `CHECK_REVIEW`, `CHECK_WORK` | A returned reviewer, coder or build result on a started ticket during this assignment and within 30 minutes. Verify whether the verdict is posted and what work remains. |
| `RESOLVE_FINDINGS`, `CHECK_BUILD` | GitHub requests changes or reports failed checks at the linked head. A failed build worker also prompts investigation. |
| `CHECK_MERGE` | GitHub reports approval, passing checks and a mergeable head. Verify independent review, targeted tests and the exact head before merging. |
| `CHECK_CLEANUP` | GitHub confirms an exact bound cleanup request or a completed ticket's merge under this assignment in the last 30 minutes. Check acceptance and remaining cleanup. |
| `CONTINUE_TICKET` | A started delivery ticket has a complete set of one or more exact merged PR attachments. Advance its remaining acceptance work using the `linear:<TICKET>` subject. |
| `START` | After existing duties, consider an assigned unstarted Specced ticket with no attachments or PRs. It must pass ready queue and capacity checks. Verify ownership and overlap. |

Checks and reconciliation read GitHub through `gh` for linked PRs in program
repositories. Stop reads the same facts from a 60-second relay cache. On a
started delivery ticket, the guard can select one actionable open PR with a
fresh matching head. It takes validated closed or merged links from the tracker
snapshot and checks any available fresh GitHub records for conflicts. Duplicate
links, drafts and multiple open PRs require clarification. A bound request on
a ticket with any linked PR must name the repository and PR number. A scoped
Stop refusal names the fact that prevented it from deciding.

### Request a service or slice

A binding limits continuation to one repository and role. Read the lane's
`scope_set_at_ms` from `lead check`. Use a stable request ID for each output.

```text
ix-board program lane bind P host:workspace:tab --role reviewer --domain owner/repo --ticket P-40 --request review-21 --scope-set-at-ms 1797122012965 --pr 21
ix-board program lane bind P host:workspace:tab --role reviewer --domain owner/repo
ix-board program lane unbind P host:workspace:tab
```

The first command requests `REVIEW` for a linked PR. A `coder` receives `CODE`,
an `integrator` receives `RESUME_BATCH`, a `specialist` receives `SERVICE`,
and a `code-lead` checks the specified slice. Each ticket must already belong
to the current assignment.
The second command withdraws the request while retaining the role. The third
restores ordinary delivery authority. Upgrade all program readers before writing
bindings. Earlier releases reject unknown roster fields.

Use `lead stop` for coder and reviewer lanes as well. Install it in the
native Claude or Codex session for that lane and pass its exact address.
Use a started ticket and a current request. A reviewer request always names
a ready PR. For a coder request, include the PR when the ticket has a linked
PR. A verified open draft can still carry a coding duty.
The stop decision is a bounded reminder for the assigned request. The
ordinary evidence and handoff workflow determines whether the request is done.

### Observe and enforce

Add a separate Stop hook with a timeout longer than four seconds. Start without
`--enforce`. It reads a non-recursive main Stop from the verified session and pane,
logs its decision on stderr and returns `{}` on stdout. Missing evidence,
unavailable recovery storage and deadlines allow Stop. Enforcement requests
continuation once per program, lane, ticket assignment, action and subject.
An approved queue append preserves the original assignment time and reminder
history for retained tickets. Delivery still checks the latest full scope.

Factory code-lead, coder and reviewer sessions may add `--require-halt` to
`lead stop --enforce` in their session-scoped Claude or Codex settings.
The guard checks each final `HALT` declaration against the same assignment
and available native evidence. For PR-backed done evidence use the exact
PR URL followed by `@` and the full head SHA. A handoff requires a
ticket-bound acted receipt for the exact current recipient session. A
waiting declaration requires a verified job
and a live wake whose prompt starts with `RESUME TICKET JOB`. When the
harness has no verifiable wake, the claim is held. Read decisions with
`lead events --program P`.

To require the role's turn state, also add `--role-state code_lead`,
`--role-state coder` or `--role-state reviewer` to that role's hook.
Format the report from the assigned case with `ix-board role-state`. The command
`ix-board role-state --role coder --state assigned --result move --next-move start_build`
prints a `ROLE_STATE` line with exit code 10. Include that line in the final
assistant message alongside the ticket's `HALT`. The native hook reports the
role, state and next move. A pending move, invalid declaration or unavailable
case state keeps the turn open. An independently verified HALT blocker lets a
blocked role end the turn. In protected assignment mode, matching `blocked`
report and `HALT` declarations can yield `waiting-on-coordinator` after the
assignment and transcript checks.

For a sandbox main Stop without a native lane registration, pass
`--assignment-file` with `--enforce --require-halt`. The absolute,
root-owned file has exactly `ticket`, `repository` (owner/name), and
`lane` (the exact CLI lane). Keep the file and its directories protected
from sandbox writes. The file scopes the declaration to one ticket.
The guard requires the persisted Codex transcript to record the current
session and turn's final assistant message with exactly one declaration for
that ticket. Use
`HALT {"ticket":"ABC-123","state":"done","evidence":"https://github.com/owner/repo/pull/123"}`
with a PR URL in the assigned repository, or
`HALT {"ticket":"ABC-123","state":"blocked","reason":"Coordinator input required"}`
with a nonempty reason of at most 1024 bytes. The JSON payload is limited to
2048 bytes.

A declaration in either form lets this Codex turn end as
`waiting-on-coordinator`, subject to the other Stop hooks. The coordinator
verifies the declaration and decides whether to resume or stop the lead.
For a Claude sandbox, add `--assignment-harness claude` to use the persisted
Claude main transcript for the exact session. The final text must match the
native Stop message on the current open turn. Codex is the default transcript
format and still needs the event's native turn ID.

Review-backed completion requires `--halt-authority /absolute/path/to/config.json`.
The managed host supplies a private file owned by the hook caller containing
`launcher` and `aidlc` (absolute executable paths), `directory` (the protected
controller directory), `case`, `binding_id`, `harness`, and the complete,
nonempty `required_review_methods` set from the pinned policy.
Stop uses the controller's native session read, including fresh relay and pane
placement. A review receipt requires a separate `linear_review_readback` field
supplied by the controller after independent Linear verification. It contains a
`linear_exact_head_review` document (schema 1), with `ticket`, exact `pr` URL,
`review_comment` ID, and its Linear review and disposition `comments`.
Each comment carries `id`, `createdAt`, and `body`. The workload's opaque
`artifact` field and offline status cannot release Stop. Code leads also need the accepted test
receipt and fresh provider evidence that the exact candidate merged.

The launcher receives the `aidlc` command as its argument vector and the
original native hook event on stdin. It passes the Ready socket to the approved
relay hook while the controller waits, forwards exactly Ready and Readback as
newline-terminated JSON frames, and returns the runtime command's status. The
guard shares one deadline across the invocation and both frames. The launcher
receives the absolute `CLOCK_MONOTONIC` deadline in nanoseconds via
`IX_BOARD_HALT_DEADLINE_MONOTONIC_NS` and keeps both children in the scoped
Stop worker's process group. The top-level guard supervises that worker and
terminates its group before reaping it, including when the worker cannot finish.

Schema 1 accepts reviews and disposition rounds at the current head. The
proposed schema 2 additionally accepts a current-head reviewer disposition of
an older review when independent controller readback supplies its exact prior
assignment and all findings are resolved. The `prior_assignments` entries bind
the original `case`, `plan_revision`, `assignment_generation`,
`controller_generation`, reviewer `seat`, `candidate`, authorized `from_ms`
and `until_ms`, and immutable `comment_ids` to the envelope's ticket, PR and
method. A lead-based coverage chain still requires a separate versioned proof.
All comments must exist by the current receipt observation time.

The assigned reviewer's `record_clean` or `record_with_findings` turn is a
separate schema 1 `reviewer_turn` outcome tied to the independently verified
original comment and its finding IDs. It does not clear delivery. The current
runtime does not emit the independent readback or reviewer-turn fields. Missing
provider verification, required methods or launcher rendezvous holds Stop.

For native coder and reviewer children, configure a `SubagentStop` entry
for the factory role in the parent session with the same lead Stop command.
The guard verifies the native child ID against that parent and resolves
its ticket from the verified worktree. A child cannot use a parent's cron
as evidence that the child will resume. Child hooks require a harness
version that supplies the native child and role identifiers.

```text
ix-board lead recover --program P --lane host:workspace:tab
ix-board lead recover --program P --watch
ix-board fleet tick --program P --recovery observe
```

[Inspect mechanical transitions](coordination-events.md) to trace changes that led to a decision.

Invoke recovery when a build, review or dependency changes. Omit `--lane` to
check the roster. `--watch` subscribes to `work-events` and `coord-events`
before its initial reconciliation. It batches lane changes with a five-second
cooldown and ignores ordinary tool activity. Lane batches probe only affected
hosts. The full pass retains the historical pane census. Program changes, reconnects and
`fleet.tick_interval_secs` refresh the full selected roster. With an idle lane,
recovery shares one tracker read across the pass, with a 60-second maximum
snapshot age and a 15-second deadline. An unavailable read prevents a wake.

Recovery observes by default. Upgrade receiving inbox readers and hooks, then
the watcher that advertises `recovery-v1`, before opting into `lead recover --enforce`
or tick recovery `wake`. Both modes require `agent-msg work recover`.
Stop and recovery share a relay claim and a ten-second lane cooldown.
Queued, delivered, acknowledged and acted upon are separate outcomes.

### Replenish approved queues and activate projects

See [Approve a fixed queue and start a project](program-approvals.md) before
enabling effects. Use `program approve-queue` and `program approve-start`
as the planner. Inspect `lead recover --program P` to preview the decisions.
`--replenish`, `--activate-projects` and `--enforce` are independent.
Upgrade every reader before adding a grant.

## ix-board next

```text
Show ready work in the selected program or an explicit Linear team

Usage: ix-board next [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --team <TEAM>                  Discover work across a Linear team, independent of program membership
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --program <PROGRAM>            Restrict to the stored scope of this program (default: caller’s program)
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

### Ready queue JSON

`ix-board next --team <TEAM> --json` emits a fresh ordered queue as a
bare array. Each item has string fields `project`, `identifier`, `title`,
`reason`, and `next_step` (`specify` or `coding`). Warnings go to stderr.
`ix-board next --program P --json` returns the ordered `ready_queue` of
`scope status --program P` in the same array format, with scope warnings on
stderr. Bare `next` uses the caller's program. A missing or empty scope fails.
Use `scope status --lane ADDR` to narrow work to a lane and verify membership
in the authorized program before dispatch.

The following is a trimmed capture from `ix-board next --team SWM --json`
using ix-board 0.12.2. Project and issue labels are anonymized:

```json
[
  {
    "identifier": "TEAM-483",
    "next_step": "specify",
    "project": "Feedback",
    "reason": "project Feedback is Started; all recursive blockers are Completed; state Backlog maps to Specify; ordered by project priority 3, project order -45461, ticket priority 2, ticket order -244562",
    "title": "fleet status returns no lanes and unreadable probes"
  }
]
```

Stale-cache fallback wraps the array in `result` and adds `stale`,
`age_seconds`, `last_successful_sync`, `last_full_reconciliation`,
`rate_limit_until` and `failure_reason`. Preserve those freshness fields when
consuming `result`; a fallback queue does not establish current readiness.
This fallback form is defined by the CLI contract; the capture above was fresh.

The authenticated run exited 0. Without credentials the same invocation
exited 4, with empty stdout and this stderr:

```text
Linear API key is missing; run `ix-board auth login` or set LINEAR_API_KEY
```

Authenticate in the environment running the command. An empty stdout after
failure is unavailable evidence; an empty JSON array is an empty ready queue.

## ix-board project-chunk

```text
Return a project's goal, milestones, open tickets, and blocker layers

Usage: ix-board project-chunk [OPTIONS] <PROJECT>

Arguments:
  <PROJECT>  Linear project identifier, UUID, or exact name

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board search

```text
Search structured project and issue fields

Usage: ix-board search [OPTIONS] <QUERY>

Arguments:
  <QUERY>  Case-insensitive substring query

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board issues

```text
Read multiple exact Linear issues in one cached workspace request

Usage: ix-board issues [OPTIONS] <IDENTIFIERS>...

Arguments:
  <IDENTIFIERS>...  Linear issue identifiers or UUIDs, in desired output order

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board scope

```text
Set, show and report the scope of a program or a lane

Usage: ix-board scope [OPTIONS] <COMMAND>

Commands:
  set      Resolve names or refs and set a program or lane scope
  resolve  Resolve names or refs to scope references without writing anything
  show     Show a program or lane scope
  clear    Remove a program or lane scope
  status   Report project and milestone status, blockers, and ready issues of a scope
  plan     Prepare a bounded dependency-ordered handoff chunk of a scope
  hygiene  Report hygiene findings and changes for a scope
  expand   Expand a scope into its issues and prerequisite layers
  help     Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

A scope is an ordered list of initiative, project and ticket references owned by a program
(the `scope` of its document in ix-relay) or by a lane (its ix-relay lane scope). See [Scope](scope.md).

## ix-board scope set

```text
Resolve names or refs and set a program or lane scope

Usage: ix-board scope set [OPTIONS] <REFS>...

Arguments:
  <REFS>...  Initiative or project names, kind:id refs, or ticket identifiers, in order

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Program whose document holds the scope
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --lane <LANE>                  Lane address server:workspace:tab; the caller's own lane when neither flag is given
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --description <DESCRIPTION>    Plain-language description of the work; without it the current one is kept, and "" clears it
      --block <BLOCK>                Seed a lane already working a Block: label the tickets `block/<SLUG>` and lead the description with `block/<SLUG>: `, with no message. Needs `--lane`
  -h, --help                         Print help
```

Without `--description` the current description is kept; `--description ""` clears it; other
text replaces it. The output shows the resulting description.

With `--lane L --block SLUG`, the lane is one already working a Block when its program moves to
`blocks` mode: the tickets get the label `block/SLUG`, the description is led by `block/SLUG: `,
and no message is sent. A plain `scope set --lane` removes that lead token.

## ix-board scope blocks

```text
Report each Block of a program: tickets, holding lanes, open PRs and findings

Usage: ix-board scope blocks [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            The program; without it, the caller's program
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

Groups the program's open tickets by their `block/<slug>` label and shows, for each Block, its
tickets, the lanes whose description token names it, and its open pull requests. The pull
requests come from the tick-written open-PR record while it is current and complete (`prs_source`
`tick_record` with its age), otherwise from one live scan of the program repositories (`live`).
Per-Block flags: `several_blocks`, `several_prs_in_repo`, `label_without_pr`,
`lane_spans_blocks` and `title_branch_slug_mismatch`. The report also lists tickets in several
Blocks, open PRs without Block identity that name an unlabelled program ticket, lanes spanning
Blocks and title/branch slug mismatches. A source it could not read is listed under
`unavailable` (`open_pr_record`, `github_open_pull_requests`, `linear_labels`).

## ix-board scope resolve

```text
Resolve names or refs to scope references without writing anything

Usage: ix-board scope resolve [OPTIONS] <REFS>...

Arguments:
  <REFS>...  Initiative or project names, kind:id refs, or ticket identifiers, in order

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`--json` prints `{"refs":[{"kind","id","label"}…]}`. An unknown or ambiguous name exits
non-zero and prints `{"error":"unknown"|"ambiguous","input":…,"candidates":[…]}` on stdout.

## ix-board scope show

```text
Show a program or lane scope

Usage: ix-board scope show [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Program whose document holds the scope
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --lane <LANE>                  Lane address server:workspace:tab; the caller's own lane when neither flag is given
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`--json` prints `{"owner":{"kind":"program"|"lane","id":…},"scope":<scope>|null}`.

## ix-board scope clear

```text
Remove a program or lane scope

Usage: ix-board scope clear [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Program whose document holds the scope
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --lane <LANE>                  Lane address server:workspace:tab; the caller's own lane when neither flag is given
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board scope expand

```text
Expand a scope into its issues and prerequisite layers

Usage: ix-board scope expand [OPTIONS]

Options:
      --initiative <INITIATIVES>     Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>           Linear project UUID, identifier, or exact name; may be repeated
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>       Linear milestone UUID or exact globally unique name; may be repeated
      --issue <ISSUES>               Linear issue UUID or identifier; may be repeated
      --program <PROGRAM>            Use this program's scope as the selection
      --lane <LANE>                  Use this lane's scope as the selection
  -h, --help                         Print help
```

## ix-board scope status

```text
Report project and milestone status, blockers, and ready issues of a scope

Usage: ix-board scope status [OPTIONS]

Options:
      --initiative <INITIATIVES>
          Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json
          Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>
          Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>
          Linear project UUID, identifier, or exact name; may be repeated
      --color <WHEN>
          Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>
          Linear milestone UUID or exact globally unique name; may be repeated
      --issue <ISSUES>
          Linear issue UUID or identifier; may be repeated
      --program <PROGRAM>
          Use this program's scope as the selection
      --lane <LANE>
          Use this lane's scope as the selection
      --work-milestone <WORK_MILESTONES>
          Limit blocker roots and ready issues to these exact milestone IDs or names; repeatable
      --closed-since <CLOSED_SINCE>
          Report closures and PR events inside this window (for example 90m, 48h) [default: 48h]
      --stalled-after <STALLED_AFTER>
          Count started issues with no activity for longer than this as stalled (for example 30m, 4h) [default: 4h]
  -h, --help
          Print help
```

## ix-board scope plan

```text
Prepare a bounded dependency-ordered handoff chunk of a scope

Usage: ix-board scope plan [OPTIONS]

Options:
      --initiative <INITIATIVES>
          Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json
          Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>
          Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>
          Linear project UUID, identifier, or exact name; may be repeated
      --color <WHEN>
          Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>
          Linear milestone UUID or exact globally unique name; may be repeated
      --issue <ISSUES>
          Linear issue UUID or identifier; may be repeated
      --program <PROGRAM>
          Use this program's scope as the selection
      --lane <LANE>
          Use this lane's scope as the selection
      --work-milestone <WORK_MILESTONES>
          Limit handoff roots to these exact milestone IDs or names; repeatable
      --size <SIZE>
          Maximum number of open scope issues to emit
  -h, --help
          Print help
```

## ix-board scope hygiene

```text
Report hygiene findings and changes for a scope

Usage: ix-board scope hygiene [OPTIONS]

Options:
      --initiative <INITIATIVES>     Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>           Linear project UUID, identifier, or exact name; may be repeated
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>       Linear milestone UUID or exact globally unique name; may be repeated
      --issue <ISSUES>               Linear issue UUID or identifier; may be repeated
      --program <PROGRAM>            Use this program's scope as the selection
      --lane <LANE>                  Use this lane's scope as the selection
      --stale-days <STALE_DAYS>      Stale threshold in positive whole days [default: 30]
  -h, --help                         Print help
```

## ix-board project

```text
Update one of the two supported Linear project fields

Usage: ix-board project [OPTIONS] <COMMAND>

Commands:
  set-status    Set the project run state to Started or Paused
  set-priority  Set the project priority to a Linear priority value
  help          Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board project set-status

```text
Set the project run state to Started or Paused

Usage: ix-board project set-status [OPTIONS] <PROJECT> <STATUS>

Arguments:
  <PROJECT>  Linear project identifier or UUID
  <STATUS>   One of: Started, Paused

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board project set-priority

```text
Set the project priority to a Linear priority value

Usage: ix-board project set-priority [OPTIONS] <PROJECT> <PRIORITY>

Arguments:
  <PROJECT>   Linear project identifier or UUID
  <PRIORITY>  0=No priority, 1=Urgent, 2=High, 3=Medium, 4=Low

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program

```text
Show, create, check and edit programs: roles, repositories and lane rosters

Usage: ix-board program [OPTIONS] <COMMAND>

Commands:
  list    List the programs as `program show` objects
  show    Show a program's roles, lanes, scope, Herdr workspace and repositories
  create  Create a program in the relay; an existing program is never replaced
  delete  Delete a program's document at its current revision, valid or not; without a revision, only a record that does not decode
  check   Check a program scope against Linear and GitHub
  set     Set a program's roles, Herdr workspace, Linear team or enforcement
  lane    Edit or list a program's lane roster
  repo    Add or remove a repository of a program
  help    Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program show

```text
Show a program's roles, lanes, scope, Herdr workspace and repositories

Usage: ix-board program show [OPTIONS] [PROGRAM]

Arguments:
  [PROGRAM]  Program; by default the one listing the caller, else the one using its workspace

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`--json` prints `program`, `linear_team`, `herdr_workspace`, `coordinator`, `orchestrator`,
`planner`, `lanes[{address}]`, `repos[{name,purpose}]`, `scope` (or null), `revision`
(the document's relay revision) and `enforce`.

Without a program name, `program show`, `next`, `orphans`, `coordinator check|retry` and the
`fleet` commands pick the caller's program: the programs in ix-relay whose document lists the
caller in `lanes` or as `coordinator`, `orchestrator` or `planner` come first; if none does,
the programs whose `herdr_workspace` is the caller's workspace. Only the chosen program's
document is validated in full, so an invalid document of another program does not affect the
caller (`program list` reports it). Exit status:

- 2 when no program lists the caller or uses its workspace. With `--json`, stdout is
  `{"error":"no_program","workspace":"<workspace>"}`. A session that is not a Herdr-placed lead
  (`agent-msg whoami --json` answers `{"lead":false}`), or a lead with a null address, has no identity and also exits 2, with an
  empty `workspace`; pass `--program P`. Its `program list --mine` is empty apart from records
  that do not decode.
- 3 when the named or chosen program's document is invalid or does not decode, no program
  matches and a record that does not decode may be the caller's, the relay or the
  configuration cannot be read, or several programs match; the message lists them and asks
  for `--program`. `fleet status` without `--program` is the one exception for a relay that
  cannot be reached: it runs unscoped and reports the relay as an `unreadable_source` defect.

Program names are case-sensitive. A name that matches no program but differs from one only
in case exits 3 with `no program X; did you mean Y`.

## ix-board program list

```text
List the programs as `program show` objects

Usage: ix-board program list [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --mine                         Only the programs the default-program rule picks for the caller
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`--json` prints `{"programs":[...],"unreadable":[...]}` and exits 0. `programs` holds one
`program show` object per valid program document in ix-relay; `unreadable` holds
`{"program","revision","error"}` for each document whose body fails the schema, and with a null
`revision` for each record that does not decode at all, which is also warned about on stderr and printed in text output. Both lists are empty when the relay holds no
program. `--mine` keeps the programs the rule above picks for the caller, all of them when
several match, and lists as unreadable only the documents that may be the caller's: their raw
JSON roster, roles or workspace match the caller.

## ix-board program create

```text
Create a program in the relay; an existing program is never replaced

Usage: ix-board program create [OPTIONS] --coordinator <COORDINATOR> --workspace <WORKSPACE> <PROGRAM>

Arguments:
  <PROGRAM>  Program name

Options:
      --coordinator <COORDINATOR>    Coordinator address server:workspace:tab
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --workspace <WORKSPACE>        Herdr workspace of the program's sessions
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --linear-team <LINEAR_TEAM>    Linear team key of the program's tickets
  -h, --help                         Print help
```

## ix-board program lane add

```text
Add a lane to the roster

Usage: ix-board program lane add [OPTIONS] <PROGRAM> <ADDRESS>

Arguments:
  <PROGRAM>  Program
  <ADDRESS>  Lane address server:workspace:tab

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --slots <SLOTS>                Tickets the lane works at once
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program lane remove

```text
Remove a lane from the roster

Usage: ix-board program lane remove [OPTIONS] <PROGRAM> <ADDRESS>

Arguments:
  <PROGRAM>  Program
  <ADDRESS>  Lane address server:workspace:tab

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program set

```text
Set a program's roles, Herdr workspace, Linear team, feedback project or enforcement

Usage: ix-board program set [OPTIONS] <PROGRAM>

Arguments:
  <PROGRAM>  Program

Options:
      --coordinator <COORDINATOR>
          Coordinator address server:workspace:tab
      --json
          Emit machine-readable JSON on stdout instead of human-readable text
      --clear-coordinator
          Remove the coordinator only when enforcement is off
      --diagnostics-format <FORMAT>
          Diagnostic stream format on stderr [default: human]
      --color <WHEN>
          Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --orchestrator <ORCHESTRATOR>
          Orchestrator address server:workspace:tab
      --planner <PLANNER>
          Planner address server:workspace:tab
      --workspace <WORKSPACE>
          Herdr workspace of the program's sessions
      --linear-team <LINEAR_TEAM>
          Linear team key of the program's tickets
      --feedback-project <FEEDBACK_PROJECT>
          Linear project name `problem report` files and links tickets in
      --enforce <ENFORCE>
          Whether the coordinator guard blocks turns and spends reminders [possible values: true, false]
      --assignment <ASSIGNMENT>
          How the program's lanes get work: blocks, chunks or ready_queue
  -h, --help
          Print help
```

`--assignment` sets how the program's lanes get work: `blocks`, `chunks` or `ready_queue` (the
default, which is not written to the document).

Rewrites only the given keys of the program document (checking its relay revision and
retrying when another writer changed it first) and prints the program as `program show`
does. With no option, an empty value, or a role that is not `server:workspace:tab`, it exits 3
and leaves the document unchanged.

## ix-board program repo add

```text
Add a repository to the program's `repos` list

Usage: ix-board program repo add [OPTIONS] --purpose <PURPOSE> <PROGRAM> <REPO>

Arguments:
  <PROGRAM>  Program
  <REPO>     GitHub repository owner/name

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --purpose <PURPOSE>            One line on the repository's role in the program
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program repo remove

```text
Remove a repository from the program's `repos` list

Usage: ix-board program repo remove [OPTIONS] <PROGRAM> <REPO>

Arguments:
  <PROGRAM>  Program
  <REPO>     GitHub repository owner/name

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`program repo add` appends a `repos` entry and `program repo remove` deletes one; both print
the program as `program show` does. Adding a listed repository, removing an unlisted one, an
invalid `owner/name` or an empty purpose exits 3 and leaves the document unchanged. Program documents are only written by these
commands, `program create`, `program set`, `program delete`, `program lane add|remove` and
`scope set|clear --program`.

## ix-board program delete

```text
Delete a program's document at its current revision, valid or not; without a revision, only a record that does not decode

Usage: ix-board program delete [OPTIONS] <PROGRAM>

Arguments:
  <PROGRAM>  Program

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --revision <REVISION>          The document's current revision, as `program list` or `program show` prints it; omit it only for a record `program list` shows with a null revision
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

With `--revision N`, removes the program document only while the relay holds revision N,
whether or not it matches the schema, so a program can be created again; at another revision
it exits 3, names the current revision and removes nothing. Without `--revision`, it removes
only a record that does not decode (`program list` shows its revision as null); for a valid
document it exits 3 and names `--revision` with the current revision. `--json` prints
`{"program","revision"}`, with a null revision for a removed record that did not decode. A
missing program exits 3 and suggests a name that differs only in case.

## ix-board program check

```text
Check a program scope against Linear and GitHub

Usage: ix-board program check [OPTIONS] <PROGRAM>

Arguments:
  <PROGRAM>  Program

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board program lane list

```text
List the roster against the relay registry, with unlisted workspace sessions

Usage: ix-board program lane list [OPTIONS] <PROGRAM>

Arguments:
  <PROGRAM>  Program

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --timeout <TIMEOUT>            Relay read deadline [default: 20s]
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`program lane list` lists registered sessions in the program's Herdr workspace that are not in
`lanes`, and `lanes` entries with no registration. It exits zero only when both lists are
empty. See [Program registry](program-review.md#check-lanes-against-the-relay).

## ix-board roadmap

```text
List initiatives and projects with current progress and issue counts

Usage: ix-board roadmap [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Restrict the report to the initiatives and projects in this program's scope
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board orphans

```text
List unprojected open and completed tickets in the scope's project teams

Usage: ix-board orphans [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Registered program whose scope defines the projects and their teams; the caller's program by default
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board chain

```text
Expand blocker chains from one issue or every open ticket in a program scope

Usage: ix-board chain [OPTIONS] [ISSUE]

Arguments:
  [ISSUE]  Linear issue identifier or UUID

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Registered program; when issue is omitted, expands all open tickets of its scope
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board reconcile

```text
Compare a project's Linear state with its linked GitHub pull requests and branches

Usage: ix-board reconcile [OPTIONS] <PROJECT>

Arguments:
  <PROJECT>  Linear project identifier, UUID, or exact name

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Registered program whose repositories should be searched for branches
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --stale-days <STALE_DAYS>      Staleness threshold in positive whole days [default: 14]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board agents

```text
Say whether each agent in a team's herdr workspaces is working right now

Usage: ix-board agents [OPTIONS] <TEAMS>...

Arguments:
  <TEAMS>...  Team names: herdr workspace labels, on any machine

Options:
      --json
          Emit machine-readable JSON on stdout instead of human-readable text
      --lease-metrics-url <LEASE_METRICS_URL>
          Prometheus text exposition URL containing ix-build running-owner metrics
      --diagnostics-format <FORMAT>
          Diagnostic stream format on stderr [default: human]
      --color <WHEN>
          Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help
          Print help
```

Each row's verdict is the fleet engine class of its lane, as in [agents verdicts](agents-and-drift.md#verdicts). The command reads no pane text and takes no idle threshold.

Exit status: zero when every machine and configured lease source was read. Owners in the
`ix_build_owner_running{owner="user@host:lane"}` series map onto the current Herdr machine and tab
labels (the lane is the tab label). By default the command reads the Prometheus federate endpoint
derived from `IX_PROMETHEUS_URL` or `[fleet].prometheus_url`; set `IX_BUILD_METRICS_URL` or pass
`--lease-metrics-url` to read a raw text exposition URL instead. Without readable metrics, agent
rows are retained and the report exits partial with the lease source error. When some machines are missing (they time out after 45
seconds or cannot be read) but other machines returned rows, the command prints those rows, lists
the missing machines in `missing_hosts` with reason and elapsed time, and exits with the partial
code. When no row could be read it exits with the internal-error code.

## ix-board hygiene check

```text
Report disk space, target directories, and process use for one host

Usage: ix-board hygiene check [OPTIONS]

Options:
      --host <HOST>                    Host label; defaults to the local host identity
      --json                           Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>    Diagnostic stream format on stderr [default: human]
      --root <ROOT>                    Directory containing Git clones or linked worktrees on this host
      --color <WHEN>                   Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --free-floor-gb <FREE_FLOOR_GB>  Configured minimum free space in GiB
      --idle-minutes <IDLE_MINUTES>    Configured minimum target age in minutes
  -h, --help                           Print help
```

Reports free disk space, target directories and their ages, prunable worktrees, and build
processes without a Herdr pane association. The root may contain Git clones and linked worktrees;
its directory name is unrestricted. Values
may be set in the ix-board settings file under `[hygiene]`; command-line values override the
configured ones. The default policy floor is 100 GiB for every host; the default idle age
is 60 minutes. Set `hygiene.default_free_floor_gb`, a host-specific
`hygiene.hosts.<host>.free_floor_gb`, or `hygiene.idle_minutes` to change those policy fields.
Discovery includes targets up to three directory levels below the configured root.
Targets are at depth one when the root is a checkout, depth two for flat clones,
and depth three for grouped checkouts. It skips symlinks, backups and unexpected filesystems.
Only each checkout's direct `target/` is included; source subdirectories are preserved.
`--root` overrides `hygiene.worktree_root`; both accept these layouts.
On macOS and Linux, install `lsof` and `ps`; inspection runs without elevated rights.
`process_evidence_scope: current_user` identifies the invoking user's process inventory.
Missing live cwd records, failed process commands, and unavailable build environments
leave evidence incomplete. Exited processes do not block an otherwise complete inventory.
On Linux, processes whose `/proc/<pid>/cwd` the user cannot read (non-dumpable or credential-changed
helpers such as session and agent processes) are outside the `current_user` scope; the output
reports them as `uninspectable=N`. A process running a build command is never excluded.
lsof warnings that it could not stat a mount (docker overlay and netns, gvfs, desktop portal) are
tolerated when the mount is disjoint from the root; the output reports the count as
`lsof_unstatable_mounts=N`. Any other lsof stderr line, or a warned mount overlapping the root,
leaves evidence incomplete.
On Linux, a process in another mount namespace (such as a container) whose mountinfo shows no mount
that reaches the root, on the root's device, is outside the scope too and is reported as
`foreign_namespace=N`; a bind mount, subvolume or overlay layer reaching the root, or a root filesystem on the same disk as the root, keeps it in scope.
Exit status is 0 when clear,
1 when findings exist, 2 when required evidence is unavailable, and 3 on unsupported Windows.

## ix-board hygiene clean

```text
Plan cleanup, applying it only when --apply is supplied

Usage: ix-board hygiene clean [OPTIONS]

Options:
      --host <HOST>                    Host label; defaults to the local host identity
      --json                           Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>    Diagnostic stream format on stderr [default: human]
      --root <ROOT>                    Directory containing Git clones or linked worktrees on this host
      --color <WHEN>                   Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --free-floor-gb <FREE_FLOOR_GB>  Configured minimum free space in GiB
      --idle-minutes <IDLE_MINUTES>    Configured minimum target age in minutes
      --apply                          Remove only target directories proven idle by complete process evidence
  -h, --help                           Print help
```

Dry-run by default. `--apply` removes only old `target/` directories under discovered Git
clones or linked worktrees when complete process evidence proves they are unused. It also runs `git worktree prune` in each repository whose gone worktree directories are all under the root and prints `pruned <path>` for the removed records. A cadence
`hygiene` job may run `hygiene clean --apply`, so idle targets are removed on every host
without an operator.

Cleanup checks targets and worktrees owned by the invoking user. Run it as the
account that runs the builds, in a worktree root reserved for that account.
Other users' processes fall outside this evidence scope. Cleanup rechecks ownership,
process references and modification times before removal; incomplete evidence preserves the target.

Target discovery stops at `[hygiene] discovery_timeout_secs` (default 60) or when the
paths it holds exceed `discovery_max_bytes` (default 64 MiB). The report then names the
bound in `discovery_incomplete`, exits 2, and `--apply` removes nothing.

`hygiene check --json` adds `cleanup_job`: whether a local cadence job of kind `hygiene` is
configured, its `id` and `interval_secs`, `last_run_ms` and `last_outcome`, and `overdue`,
true when no run is recorded or the last is older than twice the interval, and `failed`, true
when the last run failed.

Example policy:

```toml
[hygiene]
worktree_root = "/srv/dev/worktrees"
idle_minutes = 90
default_free_floor_gb = 100

[hygiene.hosts.host-c]
free_floor_gb = 150

[hygiene.hosts.host-b]
free_floor_gb = 100
```

Admission policy is not configured here. `max_load1` and `heavy_gate_slots` were removed from
`[hygiene.hosts.<host>]`; settings that still carry them are refused. ix-build publishes its own
policy, which `host check` and `build status` read.

## ix-board build status

```text
Render host load, memory, swap, queue and lease metrics

Usage: ix-board build status [OPTIONS] --metrics-url <METRICS_URL>

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --metrics-url <METRICS_URL>    URL returning Prometheus text exposition (for example a federate URL)
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --policy <POLICIES>            Override ix-build's published policy for a host, as `host:max_load1:max_running_leases` (repeatable)
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

Reads Prometheus text exposition from the configured endpoint and reports per-host one-minute
load per core, root filesystem free space, memory, swap, queued requests, running ix-build
leases and policy eligibility.
`--metrics-url` takes a raw text exposition URL, for example a Prometheus
`/federate?match[]=...` URL. Without `--policy`, the command reports every host in the exposition and
takes each host's policy from the ix-build series: raw one-minute load must be below
`ix_build_policy_maximum_load` and `ix_build_units_used` must be below `ix_build_units_capacity`
(units, not the running lease count, because leases consume differing numbers of units). Pass one
`--policy` per host to override that with an explicit load and running-lease limit, for example
`host-b:8:1` (raw load must be below 8 and no heavy gate may already be running).

## ix-board host check

```text
Run the local host check without arguments

Usage: ix-board host check [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

Checks local GitHub and Linear authentication, ix-build load, memory, swap,
queue and running lease telemetry, admission eligibility, and quire/quoin/rg
process working directories under `~/dev`. It prints statuses and metrics
without credential values. Host metrics come from the Prometheus federate endpoint derived from
`IX_PROMETHEUS_URL` (or `[fleet].prometheus_url`), which is the Prometheus HTTP API base; the
check selects only the ix-build and node-exporter series it needs for this host. Admission policy
comes from ix-build's own series, so no host policy is configured. Exit status is 0 when
authentication is ready, process evidence is complete, no dev-directory process is found and the
telemetry is complete, whether admission is Eligible or Ineligible (a host at capacity is a valid
observation). It is 1 for failed authentication, missing or incomplete telemetry (admission
Unknown), incomplete process evidence, or a dev-directory process. Configure the current host with `IX_BOARD_HOST` when the label cannot be resolved; without it the label comes from `HERDR_SERVER`, the Herdr identity, `HOSTNAME`, then the operating-system node name (first label, lowercased), so a cron or service context still resolves.

## ix-board fleet status

```text
Classify every evaluated agent lane from session, relay and Prometheus evidence

Usage: ix-board fleet status [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Registered program; the caller's program by default
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

Emits one row per evaluated lane with one class: `WORKING`, `WAITING`, `IDLE`, `UNKNOWN`, `BLOCKED(reason)`, `LOOP`, `STUCK`, `DEAD`, `UNREACHABLE` or `PAUSED` (FR-034). The status report is the one fleet engine: `fleet tick`, `coordinator check`, `fleet saturation` and `agents` classify lanes through it. The evaluated lanes are exactly the `lanes` of the selected program's document: `--program P`, else the program whose `herdr_workspace` is the caller's Herdr workspace. A registered lane outside that list has no row. A listed lane with no relay registration is `DEAD(not_registered)`, or `UNKNOWN` when a fresh host probe finds it live. With no program selected, every registered lane is evaluated. Relay data (registry and activity) is read from Redis through relay-core using the standard ix-relay settings; watcher series are read from the Prometheus HTTP API at `IX_PROMETHEUS_URL` or `[fleet] prometheus_url`. The working window, `max_tool_runtime` and `no_events_after` come from the relay `ix.fleet.config` series and cannot be set locally. Without a Prometheus URL, or when it cannot be read, hook evidence still classes the lanes with the documented relay defaults (working window 10m, `max_tool_runtime` 2h, `no_events_after` 30m); those rows carry `thresholds_defaulted` and one defect names the remedy. The output also lists lanes total, working and not working (UNREACHABLE counts as not working) per host. `no_events` fires only for a lane whose newest event is not `stop`, `idle`, `session_end` or `blocked`. A defect `observed_ms` is the run time; `first_seen_ms` is the relay time of the run that first saw it, read from the fleet ledger (see below), and is absent when the ledger could not be written or the defect was first seen in a run whose relay could not be read. `[fleet]` accepts `loop_stops`, `dead_after_secs`, `max_clock_skew_secs`, `push_interval_secs`, `host_timeout_secs`, `observed_window_secs` and the ledger keys listed under `ix-board fleet ledger query`. Unknown keys are refused.

BLOCKED comes from hook events only. A newest `blocked` hook gives `BLOCKED(dialog)`. A newest `stop` hook whose last class is a question gives `BLOCKED(question)`. A session record newer than that hook clears the block. Pane text is never read; `herdr agent list` gives host reachability and pane presence only. A lane with no live agent, or with more than one, has an unknown turn.

Exit status is 0 when the relay is readable and at least one lane row was produced, including reports with defects. Defects set `evidence_complete` to false and name the affected sources and lanes. An unreadable relay or failed report with no rows exits 1. A refused `[fleet]` configuration exits 3.

A lane is `PAUSED` while an operator pause set with `agent-msg work pause --lane` is in force. The pause decides the class whatever the other evidence says. The row shows when the pause ends, who set it and why: `PAUSED  paused until_ms=1764990000000 by=host-a:team:plan: quota resets at 18:00`. Its evidence names the class the other evidence gave. An expired pause is not read. `fleet saturation` counts a `PAUSED` lane as capacity no more than a `DEAD` or `UNREACHABLE` lane.

Each row also shows the lane scope (`scope`, set with `ix-board scope set --lane` or `fleet assign`), and `observed`, the ticket named by the lane's branch or worktree. An observed ticket outside the lane scope adds an `out_of_scope` notice naming both, and two lanes whose scopes share an initiative or project reference add one `scope_overlap` notice naming both lanes. See [Scope](scope.md).

`[fleet].command_output_limit_bytes` sets the maximum retained bytes per stdout
or stderr stream for fleet activity commands, including remote build status.
The default is 67108864 (64 MiB); overrides must be positive whole numbers.
An oversized stream produces an `unreadable_source` defect whose reason names
`output_limit_exceeded`, `stream`, `limit_bytes`, and the observed `byte_count`.
Excess bytes are drained without retention. Partial JSON is never parsed.
This bounds each command buffer; retained producer history still contributes
to the transfer size.

```toml
[fleet]
command_output_limit_bytes = 67108864
```

Worker discovery accepts records up to 16777216 bytes (16 MiB) by default.
Set `[fleet.activity].worker_record_limit_bytes` to a whole number from 1 through
33554432 (32 MiB). The bound includes the record's newline and applies to headers,
full transcript replay, and tail replay on the probed host.

```toml
[fleet.activity]
worker_record_limit_bytes = 16777216
```

A discovery limit retains collected workers and names the partial coverage in
`worker_partial` and the activity phrases. Partial coverage cannot confirm idle.
A missing or ambiguous referenced child carries `child_unknown` on that child;
other children remain readable. A directory outside a Git worktree reports
`git_not_a_repo = true` and the informational phrase `git: not_a_repo`.
Git probes resolve the worktree root upward from the pane cwd. These conditions
produce no `unreadable_source` defect; other Git failures retain source errors.
Updated remote probes must support the request's `worker_record_limit_bytes` field;
older probes refuse the unknown field explicitly.

### Fleet status JSON

The top-level keys are `schema_version`, `evidence_complete`, `run_ms`, `rows`, `hosts`
and `defects`. Lane records are `.rows[]`; there is no top-level `lanes` key.
`.hosts[].lanes` counts lanes on that host.

| Field | Type | Meaning |
|---|---|---|
| `schema_version` | integer | Report format version |
| `evidence_complete` | boolean | All required sources available and every lane classified |
| `run_ms` | integer | Relay-clock Unix milliseconds |
| `rows` | array | Lane records |
| `hosts` | array | Host, lanes, working and not_working counts, and the host's `evidence_complete` |
| `defects` | array | Source failures with reasons and scope |
| `open_prs_observed_ms` | integer, optional | Time of the tick-written open-PR record the rows were read with |

With a selected program, a lane that would be IDLE because its turn was not read and it owns no
running work (`turn_unknown_no_owned_work`) is checked against the tick-written open-PR record:
it is `WAITING(open_pr)` when the record shows an open PR of the lane (a PR of the lane's Block,
the PR its roster binding requests, or a PR without Block identity that belongs to no other Block
and is attached to or names a ticket of the lane scope, read from the cached tracker snapshot), stays IDLE when it shows none, and stays IDLE
with `evidence_complete` false when the record is absent, partial or older than two tick
intervals. `fleet status` makes no GitHub request.

Each lane row contains `lane`, `host`, `class`, nullable `reason`, nullable
`state_age_secs`, nullable `last_event_ms`, `evidence`, nullable
`compile_seconds`, nullable `observed` (from the branch), nullable `scope` (the relay lane scope),
nullable `current`, nullable `pause` (`lane`, `until_ms`,
`reason`, `by`, `at_ms`), `thresholds_defaulted`, `evidence_complete` and `schema_version`.
A row's `evidence_complete` is false when its class is UNKNOWN or UNREACHABLE, a
defect names the lane or its host, a lane-less defect voids every lane, or a PR
head record its decision needs is absent or older than twice the tick interval.
A host's is false when a defect names the host or voids every lane. `state_age_secs` measures age of the newest relay event.
Evidence items have `source`, `item` and nullable
`ts_ms`. Defects carry `kind`, `source`, `reason`, nullable `host` and `lane`,
`observed_ms` and optional `first_seen_ms`. Newer reports also carry lane
`activity`; see [fleet activity evidence](#fleet-activity-evidence).

`ix-board fleet status --json` on ix-board 0.12.2 returned 50 rows, exit 1,
and this shape. Arrays are trimmed; labels are anonymized:

```json
{
  "schema_version": 5,
  "evidence_complete": false,
  "run_ms": 1795910325676,
  "rows": [{
    "lane": "host-a:project:code", "host": "host-a", "class": "IDLE",
    "reason": null, "state_age_secs": 1960, "last_event_ms": 1795908365673,
    "evidence": [{"source": "relay.activity", "item": "post_tool", "ts_ms": 1795908365673}],
    "compile_seconds": 190.0, "observed": null, "scope": null, "current": null,
    "thresholds_defaulted": false, "evidence_complete": false, "schema_version": 5
  }],
  "hosts": [{"host": "host-a", "lanes": 19, "working": 11, "not_working": 8, "evidence_complete": true}],
  "defects": [{
    "host": "host-a", "lane": "host-a:project:code", "kind": "no_events",
    "source": "relay.activity",
    "reason": "last state was not quiet and no hook event within no_events_after",
    "observed_ms": 1795910325676, "first_seen_ms": 1795910325676
  }]
}
```

Print lane, class, reason and state age in seconds:

```bash
ix-board fleet status --json | jq -r '.rows[] | [.lane, .class, (.reason // "-"), (.state_age_secs // "unknown")] | @tsv'
```

The historical capture predates the current exit policy. Current reports can
exit 0 with `evidence_complete:false`; inspect `evidence_complete`, `defects` and `notices` alongside
the rows. An unreadable relay produces `rows:[]` with source defects and exits 1.

JSON is written to stdout. Diagnostics, including closed-registration summaries,
are written to stderr. Capture the streams separately before parsing:

```bash
ix-board fleet status --json > fleet-status.json 2> fleet-status.stderr
jq '{evidence_complete, lanes: (.rows | length), defects}' fleet-status.json
```

## ix-board fleet tick

```text
Evaluate the fleet once and emit the minder's action list; records the tick in the ledger

Usage: ix-board fleet tick [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --timeout <TIMEOUT>            Total wall-clock deadline, including source reads and ledger commit [default: 45s]
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --session <SESSION>            Address of the session running the tick, recorded with it
      --program <PROGRAM>            Registered program; the caller's program by default
      --scheduled-job <JOB_ID>       The fleet_tick cadence job this run with no session is, by its manifest id. A caller with a session is never scheduled, whatever it passes: it must be the minder
  -h, --help                         Print help (see more with '--help')
```

### Who may run a tick

A tick commits actions and escalation rungs, so only the program's minder (its
`coordinator`) runs it. Before it reads any source or opens the ledger, the tick
resolves its caller from `agent-msg whoami`, checked against one fresh verified
relay registration on this machine and this Herdr pane:

| Caller | Result |
|--------|--------|
| the program's `coordinator`, also when it holds the orchestrator role | runs |
| any other verified session, the orchestrator included | refused, `not_coordinator` |
| no session, with `--scheduled-job <id>` naming a `fleet_tick` job of the program's cadence manifest | runs, records no session |
| no session, with no job, an unknown job or a job of another kind | refused, `caller_unresolved` |
| a Herdr session that cannot be verified | refused, `caller_unresolved`, whatever it passes |

A refused tick exits 2; with `--json` it prints `{"error": "<code>", "message": ...}`.
`cadence run` passes `--scheduled-job` with the job's own id to every `fleet_tick`
job, so cadence timers need no change. A timer, cron or ssh run outside cadence
names a `fleet_tick` job of the manifest the same way.

`fleet tick --json` reads `fleet status` internally and prints a deterministic, ordered action list (FR-038): `push_next_ticket`, `answer_dialog`, `escalate_block`, `escalate_stuck`, `add_lane`, `escalate_stale_pr`, `investigate_lane`, `ladder_rung`, `escalate_drain`, `fix_source`, `route_dead_lane`, `route_idle_lane` and `need_ready_tickets`, each with `id`, `target`, `reason`, `severity`, `due_by`, `condition_started_at`, evidence and kind-specific `detail`, sorted by severity, subject and kind. An action id stays the same while its condition persists. Each tick commits one `tick` row, one `lane_tick` row per lane (source `tick`) and the `action` rows to the ledger; it makes no relay, Linear or GitHub write. A tick that cannot evaluate (the relay cannot be read) prints an error, exits 4 and commits nothing; a tick with source defects exits 1 after printing the list.

The in-fleet ladder: a condition's own action is rung 0, sent in the tick that first emits it. While it persists, rung 1 at 1 tick interval is the minder's own action: the tick records it in the ledger and sends it to no one. The tick then emits `ladder_rung` actions to the lane's lead (rung 2) and the orchestrator (rung 3) in the first tick at or after 2 and 3 tick intervals. No rung is sent to the worker lane, and rung 1 is not in the `escalation_rung` views. A lane with no configured lead makes the orchestrator the owner (reason `lead_unresolved`) and rung 3 goes out with rung 2's time. The tick never addresses the owner.

Settings come from the `[fleet_tick]` table: `stale_pr_after_secs` (default 3h), `drain_cap_secs` (4h), `drain_build_window_secs` (default 5m), `standing_orders_path`, `default_busy_target` (0.85), and the table `busy_targets`. A free lane slot is bounded by `[fleet.capacity_limits.<host>].lane_capacity`, the same setting saturation reads; `[fleet_tick].lane_capacity` is refused. `tick_interval_secs` stays under `[fleet]`. The orchestrator, minder, lane leads and project planners come from the selected program (`--program P`, else the caller's program): the program's `orchestrator`, its `coordinator` as minder and lead of every `lanes` entry, and its `planner` for every project. See [Program registry](program-review.md#program-registry).

Sources: the ticket references of the lane scopes are read through relay-core; a read failure is a source defect (`tick.assignments`) routed as `fix_source` in the same tick. Host busy ratio comes from `ix_fleet_host_busy_ratio{host}` in the same bounded per-host watcher read used by `fleet status`. A missing, invalid, duplicate or older-than-two-push-interval ratio creates a host-scoped `prometheus.host_busy` defect and disables only that host; the tick does not reread Prometheus for ratios. Ready unassigned work (SWM-212) remains a named seam, so live `add_lane` still waits for its `ready_work()` reader; SWM-281 does not start SWM-212. Lane pull-request activity (SWM-282) remains a named seam until its reader lands. `need_ready_tickets` reads live saturation and writes one action row per owning planner project, including `project`, `requested_count`, and the existing `emitted_at` / `resolved_at` relay timestamps. A source defect becomes `fix_source` in the tick in which it first appears. `investigate_lane` goes to the lead, not the lane, when the lane is BLOCKED. A DEAD lane and an IDLE lane whose scope holds no ticket emit `route_dead_lane` and `route_idle_lane` to the orchestrator. Without `--session` the tick records the verified caller address below; a scheduled run records none. Each tick sets `executed_at` of a `push_next_ticket` when the lane is observed working on the pushed ticket. A defect belongs to the run that reads its source: `fleet status` never closes the `tick.*` defects a tick raises. `answer_dialog` depends on the SWM-226 standing-order file: its machine-readable format is not specified, so a readable file lets the tick emit `answer_dialog` for a BLOCKED(dialog) with the block reason and no order id, and a missing or unreadable file emits `escalate_block`. BLOCKED(question) always emits `escalate_block`. A failed cadence run is a `cadence_failed` defect with source `cadence:<program>/<team>/<job>` and a `fix_source` action; it does not make the report partial. The exporter (`ix-team-exporter`) serves `ix_fleet_tick_timestamp_seconds` and `ix_fleet_tick_actions{kind}` from the last committed tick when its configuration sets `fleet_ledger`, and omits them when that tick is older than twice `fleet_tick_interval_seconds`.

Tick defaults to a 45-second total deadline; `--timeout 1m` changes it. The fleet engine runs with the configured host budget (`host_timeout`, default 20 seconds), as `fleet status` does. The fact sources then run concurrently under one shared deadline: the time left after the engine, less 5 seconds kept for the commit. Completed facts survive another source timing out. Incomplete sources appear in `unavailable` and generate source defects. Deadline and partial results exit 1; early failures preserve their defined error code and return JSON when requested. A deadline cancels the tick process group. `tick_id=0` means no result was acknowledged; inspect the ledger for a transaction committed before cancellation.

The tick JSON carries the status report's `evidence_complete`, and `incomplete_lanes` and `incomplete_hosts` name the lanes and hosts whose own evidence is incomplete.

Status and tick use the same class rules and retain source failures alongside activity evidence.

| Class | Evidence | Minder response |
| --- | --- | --- |
| `WORKING` | Recent hooks, owned completions or branch progress | Continue work |
| `WAITING` | Owned running/queued builds, live workers, monitors or named dependencies | Preserve assignment |
| `IDLE` | Closed turn; readable empty build and worker sources | Assign work |
| `UNKNOWN` | Current lane work sources unavailable | Repair source |
| `BLOCKED` | Newest hook is a permission prompt (`dialog`) or a stop on a question (`question`) | Resolve block |
| `LOOP` | Repeated identical stops without prompt, tool or artifact progress | Investigate repetition |
| `STUCK` | Open tool past runtime limit | Investigate tool |
| `DEAD` | Session ended or established lane absence | Route lane |
| `UNREACHABLE` | Current host probe failed; no positive owned work evidence | Repair access |

Each lane exposes hook silence age, owned running/queued counts, admission reasons and current worker activity in its reason or evidence. Queued-only lanes use `WAITING` with `build_admission_wait`, including admission-held queues. An expired watcher heartbeat or old `state_age_secs` remains a source defect. Parent hook silence cannot trigger idle actions while owned work runs.

## ix-board fleet assign

```text
Set a lane's scope, send it its tickets and record the assignment

Usage: ix-board fleet assign [OPTIONS] <LANE> <REFS>...

Arguments:
  <LANE>     Lane address server:workspace:tab
  <REFS>...  Initiative or project names, kind:id refs, or ticket identifiers, in order

Options:
      --description <DESCRIPTION>    Plain-language description of the work; without it the current one is kept, and "" clears it
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --block <BLOCK>                Assign these tickets as one Block: label them `block/<SLUG>` and lead the lane description with `block/<SLUG>: `. The program must be in blocks mode
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --program <PROGRAM>            The program whose roster lists the lane; refused when it is another program
      --repository <OWNER/NAME>      The repository of tickets not yet in the plan, owner/name; needed only for such a ticket
      --batch <NAME>                 The batch the tickets are worked in; default `batch-` and the first ticket
      --waits-on <BATCH>             A batch that must be finished before this one starts; repeat for each
      --depends-on <TICKET>          A ticket the new tickets depend on; repeat for each
      --risk <RISK>                  The risk level of tickets that have none, one the change pack's risk record declares
      --reason <REASON>              Why the tickets are at that level
      --require-plan                 Refuse an assignment that cannot be recorded in the plan (off by default)
      --change-pack <DIR>            Rule pack directory of changes [env: IX_BOARD_PLAN_CHANGE_PACK]
      --batch-pack <DIR>             Rule pack directory of batches [env: IX_BOARD_PLAN_BATCH_PACK]
      --landing-pack <DIR>           Rule pack directory of landing groups [env: IX_BOARD_PLAN_LANDING_PACK]
      --fsl <PATH>                   The fsl binary that checks the limits [env: IX_BOARD_FSL] [default: fsl]
  -h, --help                         Print help
```

When the program has a plan or names a change or batch pack, `fleet assign` first records the assignment in the plan (observation): tickets not yet in it are added (`--repository`), the tickets go into one batch in the order given with its `--waits-on`, `--depends-on` and `--risk`, and the ticket and batch go through the moves the packs mark `on_assign` where their lifecycle declares them from the state they are in. Assignment approves nothing: a change still waiting for approval stays where it is and a note names the moves open from there. What the plan already holds is kept: a batch, risk levels and waits are supplied only where missing. A record that cannot be made is a warning on stderr and the assignment goes on; `--require-plan` refuses it instead, before anything is sent. A refused assignment takes its record back when the plan is as the record left it. After the send the batch keeps the lane, the relay's commit time as the assignment's id, the plan revision and the ordered tickets as its `dispatch`, once: a retry changes nothing.

Resolves each argument to a scope reference as `scope set` does (names, `kind:value` refs or ticket identifiers). Reads each ticket reference (identifier, title, state, description with its acceptance criteria) from the Linear cache and sends the exact text when it fits. Above 4096 bytes the message carries ordered reference keys. The recipient must verify the stored scope and read the full tickets before acting. The relay checks the lane revision, verified session and operator pause, then stores the references and queues the message together. Omitting `--description` keeps the lane description and `--description ""` clears it. The fleet ledger records one `assignment_history` row per assignment. It then prints `sent` and exits. It does not wait for the lane and reads no receipt. Reference order describes the assignment. Fleet evidence schema 4 reports observed activity independently. A later `assign` replaces the lane scope; the ledger keeps the earlier tickets. Nothing is written to `PLAN-*.md`.

Exactly one program roster must list the lane and the caller must be its `orchestrator`, or its `coordinator` when the program names no orchestrator. Every reference must be inside that program’s scope in a fresh tracker snapshot. The command refuses, before any send: a caller that is not that assigner; names that do not resolve; tickets that are unreadable, Done, Canceled, Duplicate, merged or named twice; a ticket another lane already holds (the lane is named); the caller's own lane; an unknown lane; a lane on a host whose registry lease expired (`host_registry_stale`); a lane without exactly one registered session (`no_recipient`); a first ticket id over 64 bytes; a compact reference over 4096 bytes or any unsafe ticket text.

The report carries `lane`, `tickets`, `scope`, `sent_at_ms`, `sender_role`, `sender_addr`, `scope_set_at_ms`, `previous_tickets` and `defects`. The `assignment_history` row holds `lane`, `ticket`, `assigned_at`, `replaced_at`, `sender_role` and `sender_addr`.

The command exits 0 after a successful assignment, 3 for a local refusal and 4 for a relay or ledger failure. A rejected relay transaction changes no scope and queues no message. If the relay reply is lost, inspect the current scope and receipts before retrying. Repeating the same current order for the same recipient session and unchanged content reuses the original assignment. The message `queued, ledger_unwritable` means enqueue succeeded but the local ledger write failed. Check receipts for delivery and acknowledgement before taking further action. The ledger identifies retries by the relay timestamp and a digest of the session, sender, lane, ordered scope, description and message. Distinct assignments can share a timestamp.

With `--block SLUG` the program must be in `blocks` mode and the tickets are assigned as exactly
one Block: each gets the label `block/SLUG`, the lane description is led by `block/SLUG: `, and
the message carries the order sentence. A run whose ordered references and final description equal
the lane's held scope is a rerun: it sends nothing new and reports `resumed`. A refusal after the
labels were added removes them again. The report adds `block`, `resumed` and `labels_added`.

## ix-board fleet ledger query

```text
Print the rows of one ledger view without writing

Usage: ix-board fleet ledger query [OPTIONS] <VIEW>

Arguments:
  <VIEW>  View name, for example action_rows, note_rows, idle_minutes or defect_rows

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --since <SINCE>                Only rows within this window before the newest run (for example 90s, 20m, 4h)
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --target <TARGET>              Only rows addressed to this server:workspace:tab (target_addr)
      --role <ROLE>                  Only rows addressed to this role (target_role): lane, lead, orchestrator, planner, host or minder
      --kind <KIND>                  Only rows of this kind, for example push_next_ticket, note or problem_report
      --open                         Only rows that are not resolved (no resolved_at)
      --closed                       Only resolved rows
  -h, --help                         Print help (see more with '--help')
```

### Read your own actions and notes

Any role reads its own work without writing the ledger:

```bash
ix-board fleet ledger query action_rows --target <your address> --open
ix-board fleet ledger query action_rows --role orchestrator --kind route_idle_lane --open
ix-board fleet ledger query note_rows --kind problem_report --since 4h
```

`action_rows` holds every tick action with its kind, lane, rung, `target_role`,
`target_addr`, `emitted_at`, `due_by`, `executed_at` and `resolved_at`.
`--target` and `--role` match without case; filters combine with each other and
with `--since`. A filter on a view without its column (`target_addr`,
`target_role`, `kind`, `resolved_at`) exits 3 naming the flag; `note_rows` has no
`resolved_at`, so it refuses `--open` and `--closed`.

## ix-board fleet ledger note

```text
Append an ad hoc note to the ledger; it never creates an action or an escalation rung

Usage: ix-board fleet ledger note [OPTIONS] <TEXT>

Arguments:
  <TEXT>  The note text

Options:
      --ticket <TICKET>  Ticket the note concerns
      --lane <LANE>      Lane the note concerns, server:workspace:tab; filterable as its target_addr
      --json             Emit machine-readable JSON on stdout instead of human-readable text
  -h, --help             Print help (see more with '--help')
```

```bash
ix-board fleet ledger note "build queue paused for the release" --ticket TEAM-12
```

The note is stored with the relay time and the verified caller address (none for
a run with no session) and read with `fleet ledger query note_rows`, filtered by
`--kind note` or by `--target <lane>`. Empty text, an empty ticket or a lane that
is not `server:workspace:tab` exits 3, as does a ledger that cannot be opened; a relay failure exits 4.

`fleet status` appends each run to a schema-versioned SQLite ledger (FR-039): a run record, one `lane_tick` row per lane (class, reason, evidence, relay time of the run), per-host lane counts, and the defects with their first-seen and close times. `fleet ledger query` reads it without writing or locking. Queryable views: `action_rows`, `note_rows`, `idle_minutes`, `idle_lane_with_ready_work_ticks`, `lanes_with_ready_work`, `idle_lane_episodes_with_ready_work`, `idle_lane_episode_with_ready_work_max`, `defect_rows`, `idle_capacity_minutes_with_ready_work`, `time_to_action_p90`, `missed_idle_minutes`, `detection_to_action_p90`, `drift_lane_minutes_share`, `blocked_lane_minutes`, `idle_lane_minutes_during_build_pause`, `need_ready_tickets_actions`, `need_ready_tickets_due`, `need_ready_tickets_without_planner_order`, `failed_probe_ticks` and `probe_failure_without_routed_defect`. `--json` prints `{"view", "since_ms", "rows"}`; text prints one `column=value` line per row. `--since` is measured back from the newest run on the relay clock, never the local clock, and views without a time column (`idle_lane_episode_with_ready_work_max`) refuse it. Ready-work and remaining-assignment measures carry forward only across short gaps; capacity views return NULL and available=0 with a reason whenever sources are unknown. `time_to_action_p90` and `detection_to_action_p90` report a null p90 and a non-zero `unbounded_count` when a population includes an uncompleted action. The pause view reports `available=0` and `unavailable_reason=no pause producer`. All stored times are relay server time; a run whose relay could not be read stores the host clock in `host_ms` with `relay_unavailable`, writes no lane rows, closes no defects and prunes nothing.

`fleet ledger route-defect <defect-id> <ticket>` records a ticket for an open probe defect. It reads the current relay server time itself; closed, absent, already-routed and non-probe defects are refused.

Additional queryable role views: `plan_coverage_gap_rows`, `plan_coverage_gap_open_cycles_max`, `short_queue_open_cycles_max`, `drift_findings`, `drift_finding_open_cycles_max`, `ladder_rungs_emitted`, `escalation_rung`, `orchestrator_rungs_emitted`, `orchestrator_rung_open_cycles_max`, `escalation_rung_send_latency_max`, `escalation_rungs_suppressed`, `add_lane_action_open_cycles_max`, `investigate_lane_actions`, `push_next_ticket_actions`, `answer_dialog_actions`, `escalate_block_actions`, `add_lane_actions`, `investigate_lane_unexecuted_ticks`, `minder_addressed_actions`, `tick_actions_unexecuted_by_minder`, `minder_turns_without_committed_tick`, `cycle_events`, `dialog_answer_violations`, `answer_dialog_latency_max`, `lane_tick_rows`, `lane_span` and `cycle_missed`.

The ledger lives at `IX_BOARD_LEDGER_PATH`, else `[fleet] ledger_path`, else `$XDG_STATE_HOME/ix-board/fleet-ledger.sqlite3` (`~/.local/state/ix-board/fleet-ledger.sqlite3`). A path inside a git work tree, or on a network filesystem (NFS, SMB/CIFS, 9p, a WSL `/mnt/<drive>` path, a Windows UNC share), is refused. Writers take an exclusive lock on `<ledger>.lock` and wait up to `ledger_lock_wait_secs`; on Windows a lock file whose process has exited is broken. The ledger schema version is 15. A new ledger is built at that version. A ledger of any other version is refused without a change; delete the file to reset it. The ticket a lane is observed working on is stored as `observed` (`lane_interval.observed`, `drift_finding.observed` and the `drift_findings` view). `[fleet]` ledger keys: `ledger_path`, `ledger_retention_days` (default 30; closed and point-in-time rows older than this are pruned, open rows never), `ledger_lock_wait_secs` (default 10), `tick_interval_secs` (default 300), `cycle_interval_secs` (default 600) and `grace_secs` (default cycle plus tick). The tick and cycle intervals and grace are stored on each run, so a changed value applies to later runs only.

When the ledger cannot be opened or written, `fleet status` still prints the report and adds one `ledger_unwritable` defect carrying the reason. The report exits 0 while the relay is readable and lane rows remain usable; a failed report with no rows exits 1. An unknown view, a missing ledger or `--since` on an untimed view exits 3.

## ix-board fleet saturation

```text
Read live supply, duty and ready-buffer deficit for configured projects

Usage: ix-board fleet saturation [OPTIONS] [COMMAND]

Commands:
  collect  Collect one live saturation sample into the local fleet ledger
  help     Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --program <PROGRAM>            Registered program; the caller's program by default
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

The selected program (`--program P`, else the caller's) sets the projects: those of its scope's
project and initiative references are counted toward the ready buffer, its planner owns every project, and its `repos` (at most 20) enable
title/branch matching for unattached open PRs. See
[Program registry](program-review.md#program-registry). Configure
`[fleet.capacity_limits.<host>].build_slots` with the interim sustainable
build-slot supply and optional `[fleet.capacity_limits.<host>].lane_capacity` limits. Duty is the
mean, over the lanes the fleet engine classes `WORKING` or `WAITING`, of each lane's compile
seconds increase over the window divided by the window. A lane whose compiler series covers less
than 90% of the window is left out; a lane with no compiler series counts 0. Incomplete
coverage is unavailable with a reason. A positive project deficit emits a `need_ready_tickets`
tick action and stores `project`, `requested_count`, `emitted_at` and `resolved_at` in the
action ledger row. The read-only command does not collect history; install the included
900-second LaunchAgent on the collector host to run `fleet saturation collect` independently
of panel reads.
This command replaces no `_lead-bin` script.

## ix-board fleet capacity

```text
Read capacity discovery runs, measurements and sustainable levels

Usage: ix-board fleet capacity [OPTIONS] <COMMAND>

Commands:
  status  Print capacity discovery state and retained measurement history
  start   Start a discovery run at relay time in milliseconds
  step    Record that a new lane count is held after ramp-up
  window  Close and measure the active hold window from live sources
  end     End the open run and record its valid sustainable level, when established
  drain   Mark a lane draining and lower the six-hour lane ceiling
  remove  Record an orchestrator-directed lane removal
  help    Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

Every timestamp argument is relay-clock milliseconds. `step` requires `--lanes`,
`--lane-added-at-ms` and `--rampup-end-ms`; `--repeat-of` repeats an invalid hold at its
original step number. `step` records the hold and ramp-up
boundary; the orchestrator remains responsible for adding and removing lanes. A measured step's lane count is the number of the host's lanes the fleet engine evaluated. `drain` is refused unless the newest fleet engine run recorded within two tick intervals shows the lane present (not `DEAD` or `UNREACHABLE`). Library callers
provide a `MeasurementSource` to `measure_open_step`, which receives the persisted host, lane
count and post-ramp-up window and returns each field with value, source, availability, coverage,
observation time and an unavailable reason. Status JSON groups `hosts`, `runs`, `steps`, `levels`,
`events` and `open_windows`; each step and lane-output field includes its `source_basis` object.
`window <host> --end-ms <relay-ms>` reads Prometheus for build slots, queue wait, admission-blocked
seconds, memory and host-specific temperature, and Linear/GitHub for lane output. It requires the
configured minimum post-ramp-up window (one hour by default). Fields with under 90% coverage
serialize as `null` with an explanation, never as zero. The textfile exporter reads the same ledger
and emits `ix_fleet_capacity_recorded_level` (only when a level exists),
`ix_fleet_capacity_recorded_level_timestamp_seconds`, one-hot
`ix_fleet_capacity_discovery_state{host,state}`, `ix_fleet_capacity_draining_lanes` and the
capacity throttle and overload series.
GitHub reads use `GITHUB_TOKEN` or `GH_TOKEN` from the command's process environment; without one,
dependent output and stale-PR evidence remain unavailable.

## ix-board drift

```text
Render a deterministic drift report from versioned structured evidence

Usage: ix-board drift [OPTIONS] --config <CONFIG>

Options:
      --config <CONFIG>              JSON file containing thresholds and configured leads
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --evidence <EVIDENCE>          JSON file containing source records and completeness attestations
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --live                         Collect issue and state-history evidence directly from Linear
  -h, --help                         Print help
```

## ix-board retro snapshot

Measures a team's convergence and appends one record to its retro store. See
[retro snapshot](retro.md) for the configuration file and the metric catalog.

```text
Append one record of the metric catalog to the team's retro store

Usage: ix-board retro snapshot [OPTIONS]

Options:
      --config <CONFIG>              JSON retro configuration file
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --program <PROGRAM>            Registered program, read with no retro file from the program registry
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --window <WINDOW>              Trailing window for window metrics: seconds, minutes, hours or days (90s, 20m, 4h, 2d) [default: 24h]
      --timeout <TIMEOUT>            Bound the whole run (90s, 5m): collection runs in a supervised process stopped at the deadline, and a stopped run commits nothing
  -h, --help                         Print help
```

The command exits zero when it appends a record, even if some metrics are unavailable; their
ids are listed on stderr. It exits non-zero and appends nothing when the configuration is
invalid or the store path is refused.

With `--timeout`, collection runs in a supervised child process that is stopped at the deadline.
The record is written last, so a stopped run commits nothing; it names the stages that did not
finish and exits 1.

## ix-board retro delta

Compares the latest snapshot with the previous one and the baseline, reading only the store. See
[delta](retro.md#delta).

```text
Compare the latest snapshot with the previous one and the baseline, reading only the store

Usage: ix-board retro delta [OPTIONS]

Options:
      --config <CONFIG>              JSON retro configuration file
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --program <PROGRAM>            Registered program, read with no retro file from the program registry
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

With fewer than two snapshots the command reports that no delta exists and exits zero. A
`baseline_taken_at` that matches no record stops it with an error naming the value. Defects
are included in JSON and text output. The command sends nothing.

## ix-board retro backfill

Appends one record per UTC day from Linear and GitHub history. See [backfill](retro.md#backfill).

```text
Append one record per UTC day from Linear and GitHub history

Usage: ix-board retro backfill [OPTIONS] --config <CONFIG> --since <SINCE>

Options:
      --config <CONFIG>              JSON retro configuration file
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --since <SINCE>                First UTC day, YYYY-MM-DD
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --until <UNTIL>                Last UTC day, YYYY-MM-DD; defaults to the last complete UTC day
      --window <WINDOW>              Trailing window for window metrics: seconds, minutes, hours or days (90s, 20m, 4h, 2d) [default: 24h]
  -h, --help                         Print help
```

The command refuses a range that contains a `snapshot` record, skips days it already wrote, and
refuses a day that has not ended.

## JSON Schema export

The public wire types derive JSON Schema from their Rust definitions. Export one
from a clone of the repository:

```bash
cargo run --example export_schema -- <TYPE> > <type>.schema.json
```

`<TYPE>` is one of `Project`, `ProjectChunk`, `ReadyItem`, `DriftReport`,
`ScopeStatus`, `ScopeHygieneReport` or `ScopePlanChunk`. The
schemas describe the serialized shape, including flattened availability fields
and enum values. Downstream projects can generate TypeScript declarations from
them without copying the Rust models.

The capacity measurement reads CPU temperature from
`node_thermal_temperature_celsius{instance="<host>"}` by default. Set
`temperature_selector` in `[fleet.capacity_limits.<host>]` to a Prometheus
instant-vector selector for another exporter or a specific CPU sensor. The same
selector supplies the temperature value and its coverage check.

On macOS, `ix-board-install-launchd --program QSL` stages four
cadence jobs in `~/Library/LaunchAgents/`. It derives paths from `HOME` and the
host label from `IX_BOARD_HOST`, falling back to `hostname`. Use `--host`,
`--binary` and `--output-dir` to override those choices. Load the rendered jobs
with `launchctl bootstrap gui/<uid> <plist>` after configuring the cadence manifest.
Existing equal plists are left unchanged. Differing plists are refused unless
`--force` is supplied; the installer reports whether each file was created,
unchanged or overwritten.

## Fleet activity evidence

Each `ix-board fleet status` row carries `activity`: evidence phrases, nullable source
observations and, for an `IDLE` row, the idle proof (`epoch` and `proven_since_ms`).
The coordinator guard takes idleness only from that proof.

Configure access and policy in the ix-board config:

```toml
[fleet.activity]
working_without_progress_secs = 2700
recent_build_secs = 1800
extended_build_secs = 3600
unreported_branch_secs = 3600

[fleet.activity.hosts]
host-a = "local"
host-b = "builder@host-b.example"

[fleet.activity.owners]
"host-b:team:lane-a" = ["builder@host-b:ticket-worktree"]

[fleet.activity.linear_users]
"host-b:team:lane-a" = "lane-exclusive-native-linear-user-id"
```

Enabled Herdr machine profiles supply access when no activity host override exists.
Host collection uses current Herdr topology over the configured Secure Shell (SSH) target even when
the relay registry is stale. Stale registry warnings remain visible. A configured
`fleet.capacity_limits.<host>.build_slots` is an interim limit and adds `interim_mode`.

Build attribution defaults to the complete lane address, compared without case sensitivity.
The `owners` table maps a lane to one or more ix-build owners when the formats differ.
Linear attribution requires a lane-exclusive author ID; a shared human account cannot
prove which lane wrote a comment. Missing mappings remain unknown. GitHub failures also
remain unknown.

## ix-board flow snapshot

Check saved Prometheus query results and nightly trace extracts against the
pack's rules. Stream monitors are not part of it.

```bash
ix-board flow snapshot --pack path/to/pack --metrics metrics.json --traces traces.json
```

`--metrics` takes a `flow-metrics/1` file: the query, the fact it fills, the
label that names the subject and the `/api/v1/query` response. `--traces` takes
a `flow-traces/1` file with one entry per trace. Both may repeat. The report has
format `flow-snapshot-check/1`; exit status is as for `flow check`, and a query
that could not be used is listed as not used.
[FR-073](../spec/functional/FR-073-flow-snapshot-check.md) states the files.

For a host-scheduled observation use `flow snapshot --audit-program PROG`
with traces extracted from the program's default check-in log and actions file.
Set `IX_BOARD_OBLIGATIONS` to the configured obligations note and
`IX_BOARD_TRACE_ROLE` to its role. The audit reads the configured inputs again
to check the extract's facts and records the source paths, window and role.
Paths that are valid UTF-8 are JSON strings. Other paths retain their native
units in a tagged object such as `{"unix_bytes":[...]}`.
Run `flow check --program PROG --audit` for current change evidence. Both commands append private
judgement records. A broken rule stays an observation. The timer runs
independently of agent turns and can see an overdue artifact even when no
Stop fires.

## ix-board flow extract-traces

Write the nightly trace extract of a program's coordinator from its check-in log.

```bash
ix-board flow extract-traces --program FPC --role coordinator \
  --declared path/to/Coordinator\ obligations.md --out extract.json
ix-board flow snapshot --pack path/to/agent-session-traces --traces extract.json
```

The window is `--from` to `--to` (RFC 3339), else the UTC day before today. The log is
`--checkins`, else `~/.local/state/dev-team/<program>/checkins.md`. The trace has two
facts: `longest_wake_gap_seconds`, the longest stretch of the window with no wake (the quiet time before the first and after the last wake counts, so a silent coordinator gives the whole window),
and `obligations_done`, the declared obligations check of `--role` at the end of the window
(over `--actions`, else the program's own actions file). The command holds no rule or
limit; the pack and the declared note decide. `make install-trace-extract PROGRAM=<name>`
installs a timer that writes the extract at 00:30 UTC and runs `flow snapshot` on it, so a
broken rule fails the unit. [FR-080](../spec/functional/FR-080-flow-extract-traces.md).
