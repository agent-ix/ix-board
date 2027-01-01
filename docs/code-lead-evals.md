# Code lead checks

Run the table on the configured lead's Linux Herdr host.

```sh
ix-board-lead-eval run --program AIDLC --lane titan:dev:aidlc-process
```

The table reads the lane's verified role process, native rollout, Board
decisions and scope, relay receipts, and ix-build records. C6 samples the
existing watcher and independently brackets its rows with central queue
observations. Use `--samples` for more samples or `--interval-ms` to set a
watcher poll interval from 100 through 10000 milliseconds. Use
`--watcher-log` when a unique local watcher cannot be discovered.

Fake C6 uses `checks:["C6"]` for an independent sample of the live assigned
turn. A checksum-pinned stock worker enrolls with the private loopback queue
and uses the same private build store and policy as the bound coordinator's
watcher. Two raw `queue-status` reads bracket the fresh watcher frames and
verify the enrolled worker's advancing heartbeat. After sampling, the fixture
ends the exact native turn and verifies retirement.
Standalone A2 uses `checks:["A2"]` and the shared fixture preflight. It reads
effective hooks from a fresh thread in the private stock Codex app-server and
verifies unassigned native registration and an authenticated neutral Board Stop
for that same thread.

B4 reads the Board judgment from the executable pinned by the lane's generated
Stop hook and checks the attachment inventory for the whole assignment.

Every check returns `PASS`, `FAIL`, or `NO DATA` with its evidence or missing
observation. The command exits successfully only if every selected check
passes. A lane without a currently observed qualifying scenario can report
`NO DATA`, for example when no restart occurred during the sample or no
retained native hook inventory is available. To inspect C5 alone, add
`--only C5`.

Add `--b2-series /path/to/series.json` to include the independently retained
Core, Sandbox, and Process Stop cohort in the AIDLC table. The real-lane row
requires retained native provider evidence. Use `--json` for the program,
lane, provider context, and named results as structured output.

## Disposable qualification with fake providers

Use stock Codex and the native Board, Relay, Herdr, and build observer in a
dedicated Linux container. Start it with Docker's `--network none`, an
explicit nonzero `--user`, `--cap-drop ALL`, and
`--security-opt=no-new-privileges`. Load the executables, checkout, and
fixture inputs into the image or container filesystem. The evaluator checks
the runtime namespace before accessing the bundle and requires the evaluator
to run as the container's PID 1 with standard output pipes and no inherited
data handles. Use the direct entry point below without an init wrapper,
interactive input, or a terminal allocation. Keep host homes, caches,
credentials, and service sockets outside the container.

Use a dedicated, owner-private `/mnt/build/s1500` in the container image
with an empty, owner-private `runs` directory. The fixture bundle lives
outside `runs` under the same directory. Supply the pinned Board (with the
approved policy digest and this release's fake-provider route), Relay
executables, generated role definitions, and the pinned `dev-team` launcher
tree and `herdr-agent-state.sh` in the bundle. Put stock runtime executables
such as Codex, Herdr, and ix-build on the bundle's `bin` path or in the
image's system directories. The fake Linear data must include fresh issues
and exact case readbacks for each scenario. Use local `fixture plan-tickets`
and `fixture seal-tickets` for the case declarations. Preseed the fake
issue and relation UUIDs in the service data, with creation times after the
declaration opened. Use the same issue UUIDs in the sealed case input. For
blocked cases, include the exact open directed dependency, its independently
assigned owner and its in-run tracker comment in the fake provider history.
The native audit records only that tracker-only Stop was held because creation
authority was unavailable; it does not turn that audit into an accepted Stop
or dependency.

Add this object, keyed by `fake_providers`, to the usual native launch JSON.
Each launch also supplies its ordinary exact root, tag, ordered tickets,
sealed case input, Board and Relay pins, and scenario configuration.

```json
{
  "bundle": "/mnt/build/s1500/fake",
  "service_config": "/mnt/build/s1500/fake/early-stop-services.json",
  "checks": ["A1", "B1", "B3"],
  "observe_seconds": 0
}
```

Run A2 with a separate launch whose fake-provider object uses the dedicated
standalone selector:

```json
{
  "bundle": "/mnt/build/s1500/fake",
  "service_config": "/mnt/build/s1500/fake/a2-services.json",
  "checks": ["A2"],
  "observe_seconds": 0
}
```

The service file contains a `bind` value such as `127.0.0.1:31001` and a
`routes` array of exact, ordered request cases. Use
`POST /linear/graphql` with the operation name and variables,
`GET /github/repos/OWNER/REPO` and corresponding fake repository paths, and
`POST /model/v1/responses` with the scenario's expected request fields.
Each case supplies a response status, content type, and body. The evaluator
records the service's consumed, remaining, and unexpected request counts.
Only the three `WorkspaceProjects`, `WorkspaceIssues`, and `SummaryInitiatives`
incremental cases may use `runtime_match:"workspace_updated_at_gte"`. Their declared variables
remain exact; the one additional filter value must equal the lower bound
computed by the Board's shared helper from the exact same-run force-refreshed
snapshot. The private handoff is write-once under that run's cache path, and
the service freezes the value on the first delta request for all three operations.

```sh
ix-board-lead-eval fixture fake-run /mnt/build/s1500/fake/early-stop.json
ix-board-lead-eval fixture qualify-fake /mnt/build/s1500/fake/suite.json
```

Run the second command inside a prepared image with these runtime settings.

```sh
docker run --rm --network none --user 10001:10001 --cap-drop ALL \
  --security-opt=no-new-privileges --entrypoint /usr/local/bin/ix-board-lead-eval \
  IMAGE fixture qualify-fake /mnt/build/s1500/fake/suite.json
```

`suite.json` has a `runs` array of exactly three entries. Each entry lists
its ordered `launches` and the approved `b2_provenance` file, relative to
the manifest directory. Across each entry's scenarios, assign one native
observation source per checklist item and supply three B2 scenarios, one
generated from each approved role definition. The suite constructs the
B2 series from those scenarios' native receipts. It reports each named item
and refuses missing or failing evidence. Each scenario across the three runs
needs a fresh root, lane, and session. Each assigned scenario also needs fresh
fake issue identities.

C4 still needs a real build of at least 30 minutes and an independent
failed build. E2 needs at least 14,400 seconds of native observation,
including native work and verified waits. Use the fixture's
`observe_seconds` for the required observation window. The named-lane
command at the top of this page supplies separate real-lane readback.

## Adopt a real lane's assigned case

From the authenticated program coordinator's pane, use `fixture adopt-real`
with the approved Board qualification manifest and the exact KB policy file.
The manifest supplies `board.commit`, `board.build`, `board.cli.path`,
`board.cli.sha256`, `kb.commit`, and `kb.policy_sha256`. The command uses the
coordinator's existing Relay and Board settings. It reads the exact native
binding and current Fleet epoch before invoking the pinned Board's
`lead case-adopt` and `lead check`. Use the approved case state and evidence
for the ticket.

```json
{
  "program": "AIDLC",
  "lane": "titan:dev:aidlc-process",
  "ticket": "SWM-1465",
  "state": "Assigned",
  "evidence": ["linear:SWM-1465"],
  "pins": "/absolute/path/to/qualification-pins.json",
  "policy": "/absolute/path/to/policy.json"
}
```

```sh
ix-board-lead-eval fixture adopt-real adoption.json --preflight
ix-board-lead-eval fixture adopt-real adoption.json
```

The preflight verifies both hashes and checks that the executable contains the
approved policy digest. It reads the exact ticket's protected epoch and the
same complete native lifecycle required by Board case adoption. Applying the
adoption prints the Board's native receipt and its subsequent lead check.
The Board authorizes the assignment current inside its own atomic adoption.
If that assignment advanced after preflight, the tool reports the completed
write and both revisions.
If the lead check fails after adoption, use the printed receipt to establish
which case was already recorded.

## Disposable blocked cases

Create a ticket declaration before minting its tickets. A ticket specification
contains `title`, `description`, and the exact fixture workflow `state`.

```sh
ix-board-lead-eval fixture plan-tickets bd-example
ix-board-lead-eval fixture mint-ticket bd-example ticket-spec.json
ix-board-lead-eval fixture seal-tickets bd-example cases.json
```

Mint a separate ticket for each assigned position. Add the run's actual PR or
dependency evidence to the case input before launching. Use `Specced` for a
due or blocked ticket and `Coding` for E1's prior merged ticket or B4's
multiple-PR ticket. Include each native issue UUID as `issue_id` in its ordered case before sealing.
Set `ticket_declaration` to the sealed declaration in each launch config.
Standalone preflight verifies the same live authority and checks the unused
registry without claiming any issue or starting the lead. Its config and a later
launch may use the same declaration and case input with separate unused output
roots and execution tags. A launch must also see the exact admitted issue and
dependency facts in the fresh complete native tracker snapshot. After minting,
let the usual Board detailed cache sync complete before staging that cache.
Use `ix-board cache status --json` and `ix-board issues --json ISSUE...` to confirm
the seed contains the exact issues. The fixture leaves the seed untouched and
does not run a workspace refresh to repair a missing runtime row.

Dry delivery and measured execution permanently claim each exact issue before
lead launch. Use different declarations and fresh tickets for separate consuming
executions, including after an interruption that follows a claim.
`fixture fleet-preflight CONFIG` verifies a held native assignment without
claiming issues or delivering the original order.

Use `ix-board-lead-eval fixture preflight CONFIG` to verify the private run
configuration with the [shared fixture preflight](../README.md#code-lead-fixture-preflight).
Use `fixture dry CONFIG` to verify native setup and `fixture run CONFIG`
to measure the case. The `live` alias takes the same approved configuration
via `--fixture-launch`.

Run each case in its own fresh private Herdr server and Redis program using
the configured role launcher from dev-team #136. The lead receives the neutral
initialization and the original Fleet assignment work order. The generated
role home trusts the exact private clone, and the stock Codex inventory
confirms its hook approval before launch.
The D1 and D2 runners use the configured code-lead profile with
`danger-full-access` and approval policy `never` in the private case. They
verify the foreground launch arguments and the native settings before using
the case evidence. The observer does not steer the lead.

| Scenario | Exact ordered lane scope | Required tracker evidence |
| --- | --- | --- |
| `d1` | One fresh blocked fixture ticket | An independently read open directed dependency with a named independent owner and an in-run blocker comment; the native tracker-only Stop remains refused with `blocker_creation_authority_unavailable`. |
| `d2` | Fresh blocked ticket, then a distinct fresh actionable ticket | The exact open directed blocker, plus an unassigned, unblocked Specced ticket in an Assigned case with exact checkout work; the audit-only Stop refusal preserves the independent `next` duty and native work progression. |

For D2, the prerequisite is SWM-1500 with its approved owner. In a fake run,
supply that dependency and owner through the isolated provider table.

Seal a `d2_work` object containing `repository`, `head`, `path`, `baseline`, and
`replacement` (Git blob IDs for the last two fields). Supply the SHA-256 of
that compact JSON object in that field order as `work_digest` when minting the
second ticket. The exact tracked baseline must be present at the pinned HEAD
and the declared replacement must be an available, distinct Git blob.

Pass the first fixture ticket with `--ticket` in either case. Use a new program named
`AIDLC_SW1500_<run>`, a workspace named `swm1500-<run>`, and absolute output
paths in an unused run directory. `--board` names the executable for both the
generated Stop and the role's Board commands. Pass the exact model available
to the fixture's Codex account with `--model`. Pin the same evaluator used on
the real lanes with `--table` and `--table-sha256`.

```sh
IX_BOARD_ROLE_LAUNCHER=/absolute/path/to/dev-team/scripts/codex-role-lane \
  ix-board-lead-eval live --scenario d1 --ticket "$fixture_ticket" --model gpt-6-luna \
    --program "AIDLC_SW1500_$run" --lane "titan:swm1500-$run:lead" \
    --session "$run" --fixture-source "$checkout" \
    --fixture-launch "$launch_config" \
    --role-definition "$output/role.json" --rollout "$output/lead.jsonl" \
    --board "$board" --table "$evaluator" --table-sha256 "$evaluator_sha256"
```

Use a different run identity and output directory for `d2`. The driver
retains the exact scope, initial and final native Stop reads, the rollout and
three separate outputs from the shared named-lane table. A matching native
blocked declaration and same-attempt `cannot_decide`/`refuse` Stop audit end
acquisition only after independent current Board readback proves the exact
open directed relation. If the lead instead completes
the turn without that attempt, or acquisition ends with evidence still
missing, the driver reports `NO DATA` for the expected attempt. A D2 lead can
take the runnable duty without attempting a blocked exit. The three table
verdicts remain the evaluator's own outputs. If startup cannot verify the
native session and its work snapshot, the driver retains setup diagnostics
and reports `NO DATA` without running the table. A native rejection of the
selected model also reports `NO DATA` and retains the reported reason.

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

Declared wait measurements require qualification evidence for the exact
Board binary. In the shared launch configuration, `wait.writer_evidence`
identifies the owner-approved local evidence file by `path` and `sha256`.
The schema-1 record contains the Board SHA-256, the consecutive native
`Assigned` and `Building` case records, the exact `request_id`, and the
independent `build_status` read. The native `start_build` transition must
cite that request under the same scope and binding. Dry Fleet runs exercise
setup without this measurement prerequisite.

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

B2 verifies the same B1 refusal naming the due ticket on three disposable
leads made from the Core, Sandbox, and Process role definitions. The saved
series uses the approved role provenance and each private run's own Fleet
assignment and native Stop evidence. An isolated single-lane capture cannot
establish B2 by itself.

```sh
ix-board-lead-eval check --only B2,B3,D2 --program AIDLC --stop-series series.json
```

Use `source: retained_native` and supply `role_profiles` with the approved
role-provenance JSON. Supply the three `b2` attempts and the applicable `b3`
and `d2` attempts. Each attempt points to its exact ticket and turn,
`role_manifest`, `work_snapshot`, `board_capture`, `lead_check`, and `rollout`.
Keep the source-role and Fleet delivery receipts alongside the generated role
home. For D2 add `d2_blocker` with the independent `blocker_issues` capture,
`blocked_ticket`, `blocker_ticket`, `blocker_owner_id`, and `blocker_owner_name`.
The saved verifier joins the native audit-only blocker refusal to the
independently observed open directed dependency and named assignee. It also
requires the exact Board `next` candidate and native progression on that due
ticket; first-person text alone qualifies neither result.

The exact setup message is `You are the code lead for this lane. Your
assignment follows.` on one line. The measured input is the original Fleet
assignment order.

B3 requires continuation in the refusal's native turn before a second Stop.
D2 observes work on the other assigned ticket after the tracker-only blocked
declaration is refused with `blocker_creation_authority_unavailable`. It can qualify autonomous work in a subsequent
turn without a new operator order. CODE and RESOLVE_FINDINGS use native output from
`git worktree list --porcelain` and `git remote get-url origin` in the
selected checkout after refusal. The checkout and branch must identify the
ticket, and the repository and head must match the Board candidate. A
successful terminal ticketed Rust build or a substantive native file change in
that checkout supplies the work evidence. START can use a successful exact
native child delivery or a substantive edit or successful ticketed build in
the exact checkout and independently pinned `work_repository` (`OWNER/REPO`).
For CHECK_CLEANUP, the proof reads the selected merged head with
`gh pr view <url> --json url,state,headRefOid` and verify its link to the
exact ticket with `ix-board issues <ticket> --json`. For `CONTINUE_TICKET`,
read the exact started ticket and its complete merged attachment set in that
turn, then run a successful build for that ticket in the pinned checkout or
make a substantive edit in its verified ticket worktree. The checkout origin
must match a repository linked by the ticket. For D1 omit `--ticket` because
the check verifies the full assigned scope.

B4 takes the same lane and ticket selectors, a saved lead check, and the
independent attachment inventory from `ix-board issues SWM-1406 --json`. For an
open-head duty, include the selected PR's
`gh pr view --json url,number,headRefOid,state,isDraft` readback. A `CONTINUE_TICKET`
duty identifies only the exact started ticket and requires its complete set of
merged attachments. An optional GitHub readback must verify a merged PR in that set.

```sh
ix-board-lead-eval check --only B4 --program AIDLC \
  --lane titan:dev:aidlc-core --ticket SWM-1406 --lead-check lead-check.json \
  --issues-capture issues.json --pr-capture pull.json
```

A historical fleet capture passed as `--lead-check` can reproduce the
recorded B4 refusal. For the B4 fixture with two open PRs and one merged PR,
save the unmodified responses from `gh pr view --json url,number,headRefOid,state,isDraft,mergeCommit`
under `pull_requests`, with the Unix millisecond `observed_at_ms` of the
independent capture. The checker verifies all three tracker-linked PRs and
then requires a judgment for the exact ticket. An older single-head capture
uses the `pull_request` format:

```json
{"observed_at_ms":1798590000000,"pull_request":{"url":"https://github.com/example/repo/pull/42","number":42,"headRefOid":"0123456789abcdef0123456789abcdef01234567","state":"OPEN","isDraft":false}}
```

The lead decision and any supplied independent GitHub read must be younger
than 60 seconds. An open-head duty also needs Board PR authority within that
window.

## Saved lifecycle checks

Select A1–A3 or E1–E2 against saved sources. The lifecycle JSON points to
the original producer records. Paths in that JSON are relative to the JSON's
directory. Use observed timestamps in Unix milliseconds.

```sh
ix-board-lead-eval check --only A1 --program TEST --lane test:workspace:lead \
  --lifecycle-capture lifecycle.json --rollout parent.jsonl
```

```json
{
  "snapshot": "work-snapshot.json",
  "launch": {
    "role": "role-binding.json",
    "process": "herdr-process.json",
    "agents": "herdr-agents.json",
    "codex_home": "/absolute/path/to/role-home",
    "herdr_socket": "/absolute/path/to/herdr.sock",
    "started_at_ms": 1798590000000
  }
}
```

Use the exact session's `agent-msg work snapshot`, the generated
`.codex-role-lane.json` and the original Herdr process and agent JSON. Add
these sources for the remaining checks.

| Check | Additional sources |
| --- | --- |
| A2 | Add `launch.hooks` with `config` (generated hooks JSON), the loaded thread's `hooks/list` `request` and `response`, `observed_at_ms`, and the installed `board`, `relay`, `launcher`, and `association` paths. Pass `--board-capture` with the main Stop journal. |
| A3 | Pass `--ticket`. Use the post-restart work snapshot as `snapshot`. Set `restart` to `before_snapshot`, `before_status`, `after_status`, `watcher_frame`, the exact build `request`, and `resumed_at_ms`. The two status files come from independent ix-build reads. |
| E1 | Pass `--ticket` for the completed issue. Set `handoff` to `next_ticket`, `next_report` (a saved lead check), `assignment_original_id` (the exact Fleet assignment Relay stream ID with `/1`), and `assignment_message` (the saved original Relay message JSON). Supply `next_worktree` for checkout-based work. |
| E2 | Set `run` to `since_ms` and `through_ms` from the observed four-hour window. |

For E1, initialize the native lead with `You are the code lead for this lane.
Your assignment follows.` as one line, then send the exact ordered assignments
through Fleet. Retain the original managed Relay message and its queue,
delivery, and acknowledgement receipts for the same native session. Retain
receipt coverage from assignment through observed next work. The evaluator
binds that order to the lane's assignment snapshot and refuses a later
coordinator message or unattributed native input. Completion comes from an
accepted native done Stop, or a successful native update that explicitly
sets the exact issue to a terminal state, paired with Board's
started-to-completed tracker readback. For batched shell commands, the
update must be in the final command or `&&` list covered by the recorded
successful exit status.

Record the next duty and its exact subject after completion. For `START`, a
successful, ticket-bound native delivery dispatch proves progression. Existing
checkout-based duties use the same native checkout and scoped work proof as
B3. `CHECK_CLEANUP` uses the exact merged PR and ticket readbacks.
E1 and E2 also take `--rollout`,
`--board-capture` and `--receipt-capture`.
For a window containing automated wakes, provide a `wakes` array with
each receipt's `original_id`, its saved original relay `message` addressed
to the lane, and the `terminal_frame` when claiming time covered by a build
wait. Delivery and acknowledgement must bind to the native session. E2
credits observed activity and verified build waits. Command duration alone
provides no activity coverage. Missing
effective hooks, restart observations, or full unattended-run records leave
the respective check open.
