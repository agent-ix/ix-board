---
type: how-to
description: Check scoped worker obligations and give Claude coordinators bounded reminders before they stop.
---
# Keep a coordinator checking its workers

Run coordinator checks on the program's configured schedule, then let the Claude Stop hook check fresh evidence before reminding the coordinator about overdue actions.
Run these commands on the coordinator's host with ix-board, ix-relay, Herdr, authenticated Linear access and `gh` available.

## Configure the program

Add a shared state path to `~/.config/ix-board/config.toml`. Use an absolute path.

```toml
[coordinator]
state_path = "/home/user/.local/state/ix-board/coordinator.sqlite3"
```

`[coordinator]` holds only `state_path`. The guard refuses `[coordinator.programs]`, and
ix-board refuses `[programs.<P>]`: programs live in ix-relay.

Every program uses the same state database. The coordinator-wide cooldown applies across programs and session restarts.
Program keys and relay addresses ignore case. Label spaces are preserved.

Create the program with the program commands; the document uses the
[program format](program-review.md#program-document).
It names the coordinator's verified three-part relay address.
List the repositories and worker lanes that this coordinator owns, and set the
program scope. Exclude the coordinator itself from worker lanes.

```bash
ix-board program create QSL --coordinator host-a:QSL:plan --workspace QSL
ix-board program repo add QSL agent-ix/filament-spec-language --purpose "Compiler and runtime work"
ix-board program lane add QSL host-b:QSL:code
ix-board scope set --program QSL "QSL Compiler, Runtime & Tooling"
```

The collector resolves the scope's projects against a complete bounded Linear snapshot.
It checks current lane assignments, open pull requests, blocker references and the branches that name a ready candidate before identifying unowned ready work. A GitHub repository that cannot be read is reported as its own `github.pulls:<owner>/<name>` or `github.branches:<owner>/<name>` source finding; lanes stay verified.
The program's `lanes` list is the roster: the check evaluates exactly those lanes and no others.
A lane's tickets come only from the ticket references of its ix-relay lane scope.
A shared human assignee alone does not establish worker ownership. Branch-only ownership remains uncertain until reconciled.
Missing projects, lanes, references or source coverage produce `UNKNOWN`. There is one exception. When every lane is working or waiting and scope membership was read, an unreadable GitHub source or one lane's failed continuation read gives `WAITING` with `evidence_complete: false`, and the Stop hook still holds.

## Run the check

```bash
ix-board coordinator check --program QSL --json
```

The check refreshes evidence and records its own observations. It classifies lanes with the same fleet engine as `ix-board fleet status`.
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
| `UNKNOWN` | Required evidence is unavailable, other than the exception above | 1 |

Read `findings` even when reminders are suppressed. Each finding includes its stable `id`, action, eligibility, suppression and escalation state.
`inventory.unavailable` names readiness sources that could not be read. A
failed inventory read also has its own source finding, including the allocation
hold and reevaluation time when the request budget is held.
`evidence_complete` describes evidence coverage. A positive action can remain actionable while another source is incomplete.
An empty ready queue excuses only empty staffing. Assigned idle work and source faults remain visible.
Treat `inventory.ready` as one shared finite pool: assign each ticket at most once through the existing workflow, refresh after a committed assignment, and let excess lanes remain idle when the pool is exhausted.
Guard outcomes and scope or ownership conflicts override unconditional staffing or queue-fill targets.
`WAITING`, `UNKNOWN` and `NO_READY_WORK` do not authorize an idle push or repeated task creation.
Notification cooldown never consumes the initial delivery of a distinct committed fleet action.

### Paused lanes

An operator can pause a lane, for example one whose quota is spent, with `agent-msg work pause --lane <lane> --until <time> --reason <text>`. The lane stays in the scope.
While the pause is in force, the check parks the lane:

- its class is `PAUSED`, even when the lane has no registration;
- it gets no finding and no source fault;
- it does not count against `evidence_complete` or `WAITING`;
- it is listed under `parked` with the end time, reason and who paused it.


The lane keeps its lane scope.
Findings it had before the pause are kept with their reminder counts and come back when the pause ends.
A pause does not change the scope revision.

### Lane scope and observed ticket

When the ticket a lane is observed working on (from its branch or working directory) is outside its lane scope, the lane carries `out_of_scope`, for example `out_of_scope: observed ticket SWM-7 is outside the lane scope ticket:SWM-1`.
An assigned-idle finding for the lane adds that line to its action.
The check adds no finding, fault or prompt of its own.

### Reset the state database

The state database at `[coordinator] state_path` has a schema version.
The check refuses a database of any other version with `unsupported coordinator store version; delete the state database to reset it`.
Delete the file to reset it. The next `check` creates a new one. Reminder counts and cooldowns start again.

## Attach the Stop hook

Start in observation mode (`enforce` false, the default) and inspect several checks.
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
Run `ix-board program set QSL --enforce true` after checking that the configured coordinator and worker scope match your session.
With `--refresh`, a verified matching coordinator runs one bounded check before the hook evaluates reminders.
If its saved identity hint is absent or belongs to an earlier session, one cheap leased-directory lookup may verify the exact configured native session and pane before that check.
The lookup and check share the deadline; the lookup cannot claim a reminder.
The hook skips that remote refresh for observation mode, subagent events and callers whose genuine identity cannot be verified.
It verifies the fresh native session and pane binding before claiming a reminder.
Without `--refresh`, the hook reads only a cached check at most two minutes old.
In reminder mode an unreadable, missing, stale or superseded report permits Stop and reports a diagnostic when appropriate.

Set the Claude hook timeout above the check deadline.
Choose a bounded deadline supported by measured source reads; check deadlines can be at most 120 seconds.

The hook returns one `block` decision with bounded instructions when an eligible reminder is due.
For an explicitly scoped `--program P --refresh` launch, every subsequent
main Stop marked `stop_hook_active` uses the completion check. Reminder
cooldown and exhaustion do not release that continuation. Claude factory
launches need `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=0` in their session settings
to honor refusals beyond the client's default limit.
It also allows subagent events and mismatched coordinator sessions to stop.

For a factory coordinator that must verify completion before ending the turn,
add `--require-complete` to its own session's `--program P --refresh` hook.
Install this mode through the coordinator's launch settings, since missing
identity or configuration also holds Stop. A verified different session can
stop. The completion rule applies on every main Stop, including
continuations, and refreshes current roster assignments and blocker evidence
before each decision. A prior cached `CLEAR` report cannot authorize a Stop
after a lane receives new work. Unknown evidence, elapsed refresh deadlines,
or a scoped ticket assigned to an idle lane without a recorded blocker keep
the gate closed. An active operator pause with a reason, or a verified
dependency blocking all work on the lane, is a recorded blocker.
A source fault retains its durable escalation state after its notification.
Reminder cooldowns and escalation limits still apply to notifications. They
do not permit an unfinished turn to end. Wait for the existing source
reevaluation or the owned worker while resolving the hold.

Add `--require-halt` to a factory coordinator's scoped
`--program P --refresh --require-complete` launch when the role instructions
use halt declarations. The hook consumes the worker hook's exact-ticket
`HALT` declaration contract without adding coordinator-specific fields or
states. Missing, stale or incompatible evidence keeps Stop blocked. Each
enforced Stop reports the coordinator through the shared `ROLE_STATE` line in
`systemMessage`, including its typed state, result and next move. Use the
session's native configuration in Claude or Codex. For Claude factory sessions
set
`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=0` in the launch settings so the client
honors refusals beyond its default continuation limit.

The complete enforced hook command is:

```bash
ix-board coordinator hook --program P --refresh --require-complete --require-halt --timeout 30s
```

This mode independently checks current staffing and coordinator actions.
A queued item, a quiet wake or a reminder cooldown cannot clear an item
without a verified working lane. An unreadable source keeps the gate
closed. Use the current coordinator check to route unresolved work.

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
An assignment is confirmed by fresh work on its assigned ticket or a verified disposition.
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
A source fault is reported once.
It stays open in `ix-board coordinator check` and is not repeated.
A prompt that holds only source faults asks you to route each one once to its owner and push no work.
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
