# Code lead checks

## Build watcher

Collect fresh samples from an existing `ix-board lead recover` watcher log.
The evaluator reads the central queue before and after collection so it can
check whether an empty watcher result agrees with the queue.

```sh
ix-board-lead-eval check --only C6 --program TEST \
  --watcher-log test:workspace:lead /path/to/lead-watch.jsonl \
  --samples 2 --timeout-ms 105000
```

For a saved capture, each `--capture` pairs one exact
`server:workspace:tab` lane with its unmodified JSONL file. The program
defaults to `AIDLC`.

```sh
ix-board-lead-eval check --only C6 \
  --capture test:workspace:lead /path/to/lead-watch.jsonl \
  --capture test:workspace:reviewer /path/to/reviewer-watch.jsonl
```

The command prints one `PASS` or `FAIL` line per requested lane, including the
number of scoped samples and that the full capture was read. It exits
unsuccessfully if any supplied capture has no scoped sample or contains
incomplete, malformed, unscoped, mismatched, or `UNKNOWN` watcher evidence.
An empty `SKIPPED` result needs independent queue evidence bracketing the
sample window. A saved watcher file alone cannot establish those bounds.
`WAIT_REGISTERED` must include Codex wake registration evidence.
Terminal `QUEUED`, `DUPLICATE`, `REFUSED`, and the corresponding delivery
`SKIPPED` result must include a completion envelope whose program, lane, and
ticket match the outer watcher row.
Blank lines and plain `ix-board:` diagnostics are ignored.

Captures are read-only inputs. Keep one unmodified file per lane and include
the real watcher output rather than manually authored results.

## Wait and wake

Replay C2, C3 and C5 together using one wait attempt and its terminal wake.
Capture the Board journal, the parent rollout and any submitting child's
rollout, independent build status, verified program and lane scope,
watcher JSONL, and the receipt export scoped to that session. The evaluator
also reads the original wake message from the configured relay.

```sh
ix-board-lead-eval check --only C2,C3,C5 --program TEST \
  --lane test:workspace:lead --ticket TEST-123 --session "$session" \
  --board-capture lead-events.json --rollout parent.jsonl \
  --child-rollout child.jsonl --build-status-capture build-status.json \
  --scope-capture scope.json --watcher-capture watcher.jsonl \
  --receipt-capture scoped-receipts.json
```

Omit `--child-rollout` when the lead submitted the build in the parent
session.

## Saved Stop checks

Supply the exact lane, ticket, session and main turn. Capture the scoped
`ix-board lead check --json` before the Stop attempt, then collect
`ix-board lead events --json` and the native Codex rollout for that turn.
Choose the checks that match the exercise. Each selected check prints its
own verdict with the lane and ticket and the command exits 1 if any fails.

```sh
ix-board-lead-eval check --only B1,B3 --program AIDLC \
  --lane titan:dev:aidlc-session --ticket SWM-1389 \
  --session "$session" --turn "$turn" --lead-check lead-check.json \
  --board-capture lead-events.json --rollout rollout.jsonl \
  --worktree /absolute/path/to/the/assigned/checkout
```

B2 uses the same inputs for each of the Core, Sandbox and Process lanes. B3
and D2 verify CODE and RESOLVE_FINDINGS continuation using native output from
`git worktree list --porcelain` and `git remote get-url origin` in the
selected checkout after refusal. The checkout and branch must identify the
ticket, and the repository and head must match the Board candidate. A
successful terminal ticketed Rust build or a substantive native file change in
that checkout must follow in the same turn. For CHECK_CLEANUP, the same
turn must read the selected merged head with
`gh pr view <url> --json url,state,headRefOid` and verify its link to the
exact ticket with `ix-board issues <ticket> --json`. For D1 omit
`--ticket` because the check verifies the full assigned scope.

B4 takes the same lane and ticket selectors and a saved lead check. For a
passing verdict, provide the independent attachment inventory from
`ix-board issues SWM-1406 --json` and the selected PR's
`gh pr view --json url,number,headRefOid,state,isDraft` readback.

```sh
ix-board-lead-eval check --only B4 --program AIDLC \
  --lane titan:dev:aidlc-core --ticket SWM-1406 --lead-check lead-check.json \
  --issues-capture issues.json --pr-capture pull.json
```

A historical fleet capture passed as `--lead-check` can reproduce the
recorded B4 refusal. For a passing verdict, save `pull.json` with the
independent GitHub read time in Unix milliseconds and the unmodified
response under `pull_request`:

```json
{"observed_at_ms":1798590000000,"pull_request":{"url":"https://github.com/example/repo/pull/42","number":42,"headRefOid":"0123456789abcdef0123456789abcdef01234567","state":"OPEN","isDraft":false}}
```

The lead decision, its Board PR authority, and the independent GitHub
read must each be younger than 60 seconds when evaluated.
