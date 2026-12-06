---
type: how-to
description: Check scoped worker obligations and give Claude coordinators bounded reminders before they stop.
---
# Keep a coordinator checking its workers

Run one coordinator check every five minutes, then let the Claude Stop hook remind the coordinator about overdue actions.
Run these commands on the coordinator's host with ix-board, ix-relay, Herdr, authenticated Linear access and `gh` available.

## Configure the program

Add a shared state path and named program to `~/.config/ix-board/config.toml`.
Use absolute paths, the coordinator's verified three-part relay address, and an explicit program scope file.

```toml
[coordinator]
state_path = "/Users/peter/.local/state/ix-board/coordinator.sqlite3"

[coordinator.programs.QSL]
coordinator = "draco:QSL:plan"
scope = "/Users/peter/dev/qsl-program.toml"
enforce = false
```

Every program uses the same state database. The coordinator-wide cooldown applies across programs and session restarts.
Program keys and relay addresses ignore case. Label spaces are preserved.

The scope file uses the existing [program scope format](cli-reference.md).
List the exact projects, repositories and worker lanes that this coordinator owns.
Exclude the coordinator itself from worker lanes.

```toml
program = "QSL"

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
A shared human assignee alone does not establish worker ownership. Branch-only ownership remains uncertain until reconciled.
Missing projects, lanes, references or source coverage produce `UNKNOWN`.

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
            "command": "ix-board coordinator hook --program QSL",
            "timeout": 2
          }
        ]
      }
    ]
  }
}
```

A copyable template is in [the plugin hook examples](../plugin/hooks/coordinator-stop.example.json).
Set `enforce = true` after checking that the configured coordinator and worker scope match your session.
The hook uses only the cached check, at most two minutes old, and the collector's verified native session and pane binding.
A missing, stale, superseded or unreadable report allows the turn to stop and reports a diagnostic when appropriate.

The hook returns one `block` decision with bounded instructions when an eligible reminder is due.
It allows the following Stop continuation through `stop_hook_active`.
It also allows subagent events and mismatched coordinator sessions to stop.

## Keep one scheduled wakeup

In Claude, inspect `CronList` for a five-minute wakeup that already checks this exact program.
Reuse an existing minder or coordinator wakeup when its procedure runs the shared program check, regardless of its name.
Create only a missing wakeup with `CronCreate`, schedule `*/5 * * * *`, and this prompt:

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

Idle findings require ten minutes of contiguous fresh IDLE samples.
A sample gap over ten minutes, a changed native turn, missing evidence, a clock reversal or a named wait restarts that measurement.
Existing unresolved reminder counts survive gaps and uncertain evidence.

One prompt contains at most five findings. Each condition and its coordinator have a 15-minute cooldown.
The third reminder creates a persistent open escalation and ends automatic reminders for that condition.
The coordinator routes that escalation once, using its stable condition ID, and continues independent work.
Fresh recovery or an explicit operator retry ends the escalation.

```bash
ix-board coordinator retry --program QSL --condition CONDITION_ID --json
```

Retry resets that condition's reminder budget. It preserves the coordinator-wide cooldown and never supplies missing work evidence.

`NO_READY_WORK` permits the coordinator to finish its turn while the scheduler continues checking.
Report a planning decision once with the inventory evidence when needed.
Recheck the configured scope on later wakeups without repeating the same request or taking work from another scope.
