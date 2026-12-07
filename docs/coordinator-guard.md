---
type: how-to
description: Check scoped worker obligations and give Claude coordinators bounded reminders before they stop.
---
# Keep a coordinator checking its workers

Run coordinator checks on the program's configured schedule, then let the Claude Stop hook check fresh evidence before reminding the coordinator about overdue actions.
Run these commands on the coordinator's host with ix-board, ix-relay, Herdr, authenticated Linear access and `gh` available.

## Configure the program

Add a shared state path and register the program in `~/.config/ix-board/config.toml`.
Use absolute paths. [Program registry](program-review.md#program-registry) describes the entry.

```toml
[coordinator]
state_path = "/home/user/.local/state/ix-board/coordinator.sqlite3"

[programs.QSL]
scope = "/home/user/programs/QSL.toml"
enforce = false
```

`[coordinator]` holds only `state_path`. The guard refuses `[coordinator.programs]`.

Every program uses the same state database. The coordinator-wide cooldown applies across programs and session restarts.
Program keys and relay addresses ignore case. Label spaces are preserved.

The scope file uses the [program scope format](program-review.md#scope-file).
It names the coordinator's verified three-part relay address.
List the exact projects, repositories and worker lanes that this coordinator owns.
Exclude the coordinator itself from worker lanes.

```toml
program = "QSL"
coordinator = "host-a:QSL:plan"

[[projects]]
name = "QSL Compiler, Runtime & Tooling"
primary_initiative = "QSL Core"

[[repos]]
name = "agent-ix/filament-spec-language"
purpose = "Compiler and runtime work"

[[lanes]]
address = "terra:QSL:code"
owns = "Compiler and runtime tickets"
```

The collector resolves projects against a complete bounded Linear snapshot.
It checks current lane assignments, open pull requests, branches and blocker references before identifying unowned ready work.
An empty fleet queue does not establish availability when relay order ownership is unresolved; typed expected tickets reserve candidates, while missing attribution or coverage suppresses staffing without replaying orders.
A shared human assignee alone does not establish worker ownership. Branch-only ownership remains uncertain until reconciled.
Missing projects, lanes, references or source coverage produce `UNKNOWN`.

## Establish current ownership

When retained relay history cannot prove current ownership, the configured coordinator can explicitly adopt a complete current roster.
Pause new staffing writes while reconciling; workers may keep working.
Run these steps from the coordinator's own session:

```bash
ix-board coordinator adopt --program QSL --request-status
ix-board coordinator adopt --program QSL --draft --json > /tmp/qsl-roster.json
ix-board coordinator adopt --program QSL --request-status --missing-only
ix-board coordinator adopt --program QSL --draft --json > /tmp/qsl-roster.json
ix-board coordinator adopt --program QSL --roster /tmp/qsl-roster.json --timeout 30s --json
ix-board coordinator check --program QSL --json
```

1. Request status. `--request-status` asks every scoped lane, records the request and prints its ID and the lanes asked.
2. Poll with `--draft`. `draft_evidence.lane_replies` shows the reply used for each lane and its request. `draft_evidence.missing` names the lanes still without a reply.
3. Ask again. Busy lanes read relay text only when a turn ends. `--missing-only` asks only the lanes still missing.
4. Repeat the draft until no lane is missing. Then edit the draft and adopt it.
5. Run the check.

Each lane needs its own fresh reply. Adoption uses the freshest reply from the lane's current session to any recorded request the coordinator created. Replies may come from different requests. A request and its reply each stay usable for 45 minutes. A reply from an earlier session of the lane does not count. Requests by anyone else are ignored.
`--draft --status-request ID` also reads a request made another way, such as `agent-msg status-request`, for that run only. The draft records nothing. To keep such a request, record it with `coordinator check --status-request ID`.
The read-only draft gathers worker replies, current directory identities, per-lane assignment metadata, retained orders and named missing evidence in optional `draft_evidence`.
It leaves both completeness and paused-staffing attestations false and never infers held work or free tickets.
Before the explicit adoption command, the coordinator reviews that evidence and current artifacts, authors every held/queued ticket, evidence reference and exact release, and sets the attestations true only when verified.
This shared gather needs no human transcription, private generator or per-worker probe loop.
A status reply alone does not attest its native session or every held and queued ticket.
If any lane remains uncertain, report that evidence and preserve `UNKNOWN` rather than asserting an empty queue.
Setup requests and replies never renew automatically or add a timer.
Native bindings and cached checks retain their separate two-minute freshness bound.

The bounded JSON file has `schema_version: 1`, `status_request_ids` (one to sixteen request IDs), `complete_held_and_queued: true`, `staffing_paused: true`, `lanes` and `released_orders`.
Each lane records `lane`, `worker_session_id`, `status_agent`, all `held_tickets` and `queued_tickets`, `evidence_refs`, and an explicit `expected_plan_version`: `{"state":"never_written"}` or `{"state":"version","version":N}`.
Include held work outside the guarded ticket scope so reconciliation preserves it.
Missing assignment data differs from an explicitly verified empty plan; neither an omitted version nor `null` means empty.
An evidenced release names the exact prior `order_id`, `lane`, `worker_session_id` and `evidence_refs`; it never marks a ticket complete or excuses later orders.

Adoption requires the existing `[assign]` orchestrator role and verifies native authority through the shared `agent-msg whoami` process-ancestry identity, exact configured address/name, same pane and fresh directory entry; a session environment variable supplies no authority.
It rereads current sources rather than trusting `draft_evidence`, validates the complete roster, then pauses the previous baseline and cache before writing explicit shared assignment SETs, including empty plans, and verifies versions and readback.
A partial failure reports the lanes already written, leaves ownership paused and saves no new baseline; reconcile fresh evidence before another explicit adoption.
This pause preserves reminder budgets.
The baseline fixes the server epoch, scope, coordinator and worker identities, plan versions and evidence.
Checks require retained order coverage and an unbroken history of supported coordinator assignment changes after that epoch.
Expired retention, changed scope or identities, foreign writers or missing transition history require reconciliation and a new explicit adoption.
Checks and Stop hooks never adopt, renew the epoch, reset reminder budgets or infer ticket completion.

## Run the check

```bash
ix-board coordinator check --program QSL --json
```

The check refreshes evidence and records its own observations.
It preserves existing fleet actions, assignment outcomes and escalation rungs.
The default total deadline is 30 seconds; `--timeout 15s` chooses a shorter deadline.
A refresh attempt invalidates the older cached report before reading remote sources, including when SQLite is locked.

The report separates its result, completeness and findings.

| Result | Meaning | Exit |
| --- | --- | --- |
| `CLEAR` | No overdue action | 0 |
| `WAITING` | Workers have active work or waits | 0 |
| `NO_READY_WORK` | Complete scope inventory has no unowned ready work | 0 |
| `ACTION_REQUIRED` | A named coordinator obligation is overdue | 1 |
| `UNKNOWN` | Required evidence is unavailable | 1 |

Read `findings` even when reminders are suppressed. Each finding includes its stable `id`, action, eligibility, suppression and escalation state.
`complete` describes evidence coverage. A positive action can remain actionable while another source is incomplete.
An empty ready queue excuses only empty staffing. Assigned idle work, expired orders and source faults remain visible.
Treat `inventory.ready` as one shared finite pool: assign each ticket at most once through the existing workflow, refresh after a committed assignment, and let excess lanes remain idle when the pool is exhausted.
Guard outcomes and scope or ownership conflicts override unconditional staffing or queue-fill targets.
`WAITING`, `UNKNOWN` and `NO_READY_WORK` do not authorize an idle push or repeated task creation.
Notification cooldown never consumes the initial delivery of a distinct committed fleet action.

### Paused lanes

An operator can pause a lane, for example one whose quota is spent, with `agent-msg work pause --lane <lane> --until <time> --reason <text>`. The lane stays in the scope.
While the pause is in force, the check parks the lane:

- its class is `PAUSED`, even when the lane has no registration;
- it gets no finding and no source fault;
- it does not count against `complete` or `WAITING`;
- it is listed under `parked` with the end time, reason and who paused it.

The lane keeps its queue and its order reservations. Unknown order ownership on it still holds back ready work.
Findings it had before the pause are kept with their reminder counts and come back when the pause ends.
A pause does not change the scope revision.

### Lane focus and assignment

When a lane has an assigned ticket and its `agent-msg focus` names something else, the lane carries `focus_check`, for example `lane focus ticket:SWM-7 is not its assigned ticket SWM-1`.
An assigned-idle finding for the lane adds that line to its action.
The check adds no finding, fault or prompt of its own.

### Upgrading to a release with paused lanes

The check caches its last report per coordinator and program in the `guard_reports` table of the state database at `[coordinator] state_path`, for example `/Users/peter/.local/state/ix-board/coordinator.sqlite3`.
Reports cached by an older binary have no `parked` field and do not load. `check`, `claim` and the Stop hook then fail until the cache is cleared.
After installing the new binary, clear the cache once:

```sh
sqlite3 /Users/peter/.local/state/ix-board/coordinator.sqlite3 'DELETE FROM guard_reports;'
```

Use the `state_path` from your own configuration. Findings, cooldowns and order reservations live in other tables and are kept. The next `check` writes a new report.

### Orders the relay cannot confirm

The relay confirms that a worker read an order only from a Claude transcript.
A Codex lane never confirms one, so its orders stay unread.
The check settles such an order with later evidence from the lane's current session:

- a status reply that session submitted after the order was sent, to a status request created after the order, or
- a hook event of that session, after the order, in a worktree of the order's expected ticket.

A settled order counts as acted. It adds no unread-order fault and no stale-order flag.
It still reserves its expected ticket.
The lane's `settled_orders` lists each one, for example `order m-1 superseded by status reply status-1-1 at 1764990000000`.
A reply to a request created before the order settles nothing. Neither does evidence from before the order or from another session.
A lane lists at most 20 settled orders, newest first, and counts the rest.

The check reads status replies only for requests you record:

```bash
ix-board coordinator check --program QSL --status-request REQUEST_ID --json
```

The store keeps the newest eight requests per program, so later checks and hook refreshes keep using them.

## Attach the Stop hook

Start in observation mode with `enforce = false` and inspect several checks.
Merge the following entry into the existing `Stop` hook list in the coordinator project's `.claude/settings.local.json`.
Keep the relay's existing hooks.

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "ix-board coordinator hook --program QSL --refresh --timeout 30s",
            "timeout": 35
          }
        ]
      }
    ]
  }
}
```

A copyable template is in [the plugin hook examples](../plugin/hooks/coordinator-stop.example.json).
Set `enforce = true` after checking that the configured coordinator and worker scope match your session.
With `--refresh`, a verified matching coordinator runs one bounded check before the hook evaluates reminders.
If its saved identity hint is absent or belongs to an earlier session, one cheap leased-directory lookup may verify the exact configured native session and pane before that check.
The lookup and check share the deadline; the lookup cannot claim a reminder or establish an ownership baseline.
The hook skips that remote refresh for observation mode, a Stop continuation, subagent events and callers whose genuine identity cannot be verified.
It verifies the fresh native session and pane binding before claiming a reminder.
Without `--refresh`, the hook reads only a cached check at most two minutes old.
A missing, stale, superseded or unreadable report allows the turn to stop and reports a diagnostic when appropriate.

Set the Claude hook timeout above the check deadline.
Choose a bounded deadline supported by measured source reads; check deadlines can be at most 120 seconds.

The hook returns one `block` decision with bounded instructions when an eligible reminder is due.
It allows the following Stop continuation through `stop_hook_active`.
It also allows subagent events and mismatched coordinator sessions to stop.

## Keep one scheduled wakeup

In Claude, inspect `CronList` for the program's configured wakeup and verify what its prompt runs.
Reuse an existing minder or coordinator wakeup when its procedure runs the shared program check, regardless of its name.
An existing scheduled coordinator wake whose native Stop runs this program's configured `--refresh` already checks it even when the prompt omits the check; preserve that prompt and schedule without creating or editing another job.
Preserve a standing 30-minute cadence. The guard never shortens it or adds a five-minute job.
Create only a missing wakeup at the configured cadence; a phased 30-minute schedule can use `7,37 * * * *` and this prompt:

```text
Run /coordinator-guard QSL. Scheduled wakeup: do not create another scheduler job.
```

Each wakeup runs the check, handles eligible findings within scope, and verifies the previous action's result.
An assignment is confirmed by fresh work on its expected ticket or a verified disposition.
Queued, delivered and acknowledged messages alone do not confirm uptake.

Stop hooks run at turn completion. The scheduled wakeup supplies the next check after the coordinator has stopped.
Use existing shared monitoring to alert on a missing checker heartbeat or a dead coordinator.
The report's `observed_ms` is the checker heartbeat; schedules and successful checks must both remain observable.
User interrupts and API failures require that external supervision because they bypass normal Stop handling.

## Handle cooldowns and exhausted work

Idle findings require ten minutes of verified native idle evidence.
The tool requires verified native closed-turn evidence, trustworthy current worker/build coverage and the latest known owned activity or completion.
A parent turn's old closure alone cannot establish idle age across a longer check interval.
Recent owned completion, missing history, a changed native turn, a clock reversal or active owned work prevents inheriting the previous idle measurement.
Existing unresolved reminder counts survive gaps and uncertain evidence.

One prompt contains at most five findings. Each condition and its coordinator have a 15-minute cooldown.
The third reminder creates a persistent open escalation and ends automatic reminders for that condition.
The coordinator routes that escalation once, using its stable condition ID, and continues independent work.
Fresh recovery or an explicit operator retry ends the escalation.

```bash
ix-board coordinator retry --program QSL --condition CONDITION_ID --json
```

Retry resets that condition's reminder budget. It preserves the coordinator-wide cooldown and never supplies missing work evidence.

Source faults are evidence problems, not staffing work.
All faults for one scoped lane form one condition, and its action lists each source and reason.
A lane that cannot be classified keeps the fleet reason, for example `Unknown (pane exited)`.
A source fault other than `ownership_baseline` is reported once.
It stays open in `ix-board coordinator check` and is not repeated.
A prompt that holds only source faults asks you to route each one once to its owner and push no work.
If one of them is `ownership_baseline`, the prompt asks you to run the ownership reconciliation and route the others once.
Conditions for lanes that left the scope are deleted at the next check.

`NO_READY_WORK` permits the coordinator to finish its turn while the scheduler continues checking.
Report a planning decision once with the inventory evidence when needed.
Recheck the configured scope on later wakeups without repeating the same request or taking work from another scope.

## Make the official skill available

Install the ix-board plugin through the [Agent IX marketplace](../README.md#install).
The plugin exposes `/ix-board:coordinator-guard`; its bare name is available when no command conflicts.

For a bare personal `/coordinator-guard`, link the official skill directory from a retained source checkout.
From the ix-board checkout, run:

```bash
mkdir -p "$HOME/.claude/skills"
ln -s "$PWD/plugin/skills/coordinator-guard" "$HOME/.claude/skills/coordinator-guard"
git rev-parse HEAD
```

Record the absolute target and source commit in the rollout record, and retain that checkout while the link is installed.
Inspect an existing destination before changing it; the command above refuses to replace it.
This uses Claude's supported [personal skill symlink](https://code.claude.com/docs/en/skills#choose-where-skills-load), with no copied instructions or private wrapper.
Keep the official plugin cache unchanged. Confirm the command appears in Claude before scheduling a prompt that invokes it.
