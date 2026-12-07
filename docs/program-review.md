# Program review

Program review commands compare a program's plan with the live state of Linear
and GitHub. They share a TOML scope file and are read-only.

## Scope file

The scope file names the initiatives, projects, repositories and lanes of a
program. It holds membership and ownership. It does not hold counts, commit
hashes or versions, because those come from live data.

```toml
program = "QSL"
out_of_scope = ["Sapho"]

[[initiatives]]
name = "QSL Core"

[[projects]]
name = "QSL Compiler, Runtime & Tooling"
primary_initiative = "QSL Core"
also_in = []

[[repos]]
name = "agent-ix/quire"
purpose = "QSpec tooling and language requirements"

[[lanes]]
address = "host-c:QSL:program-review"
owns = "cross-lane QSL review"
```

| Key | Meaning |
| --- | --- |
| `program` | The program name |
| `out_of_scope` | Names of work that is deliberately excluded |
| `[[initiatives]]` | Initiatives in the program, by name |
| `[[projects]]` | Projects in the program. `primary_initiative` is the initiative that lists the project. `also_in` names other initiatives that include it |
| `[[repos]]` | GitHub repositories as `owner/name`, with a one-line `purpose` |
| `[[lanes]]` | Relay addresses in `server:workspace:tab` form and what each lane owns |

The scope file can also name the program's Linear team, Herdr workspace and
roles. See [Program registry](#program-registry).

Unknown keys are rejected. A project appears once, under its primary
initiative, and its other memberships are shown beside it. Every project in a
reviewed initiative should be in the file, and every in-scope ticket should
belong to a project.

## scope check

```bash
ix-board scope check --scope program.toml
ix-board scope check --program EXAMPLE
```

`scope check` confirms that each listed initiative and project exists in Linear
and each repository exists on GitHub. `--program` reads the scope file from the
[program registry](#program-registry). It reports projects in the program's
initiatives that the file has not placed. GitHub probes time out after 20
seconds and the error names the repository. The command exits non-zero when the
scope is invalid.

## Program registry

One scope file defines a program. The ix-board configuration lists each program
once, under `[programs.<P>]`, and points at its scope file. Retro, fleet, fleet
tick, cadence, the team metrics exporter and the coordinator guard take a
program name. They read the program's projects, repositories, lanes, Linear team
and roles from the scope file. They keep only their own settings.

Register the program in `~/.config/ix-board/config.toml`:

```toml
[programs.EXAMPLE]
scope = "/home/user/programs/example.toml"   # absolute path
enforce = true                              # coordinator guard; default false
```

An entry holds only `scope` and `enforce`. Program names ignore case. The scope
file must name the same program.

A full scope file, also in
[examples/program/example.toml](../examples/program/example.toml):

```toml
program = "EXAMPLE"
linear_team = "EX"
herdr_workspace = "example"      # default: the program name
coordinator = "host-a:example:lead"
orchestrator = "host-a:example:orchestrator"
planner = "host-a:example:plan"
plan = "/home/user/plans/example.md"
out_of_scope = ["Example work kept for later"]

[[initiatives]]
name = "Example initiative"

[[projects]]
name = "Example project one"
primary_initiative = "Example initiative"

[[repos]]
name = "example-org/example-service"
purpose = "Service code"

[[lanes]]
address = "host-b:example:lane-1"
owns = "Worker lane"
slots = 2
```

Roles are `server:workspace:tab` addresses. A role is not a worker lane, so do
not list it under `[[lanes]]`. A lane may appear only once. `slots` must be at
least 1; it is checked, and nothing schedules from it yet. `scope check` prints
`plan`; no tool reads it.

### Which tool reads which field

| Field | Read by |
| --- | --- |
| `program` | Every tool; it must match the registry entry. Retro stores and cadence runs are kept under the name in lower case |
| `linear_team` | Retro (Linear team), fleet (team keys), coordinator guard (team keys), exporter (team selector) |
| `herdr_workspace` | Retro (utilization), exporter (workspace), `scope lanes` |
| `coordinator` | Coordinator guard, fleet tick (minder and lane lead), retro and exporter leads |
| `orchestrator` | Fleet tick (orchestrator), retro and exporter leads |
| `planner` | Fleet tick (planner of every project), retro and exporter leads |
| `[[projects]]` | Retro (progress projects), fleet saturation, fleet tick planners, coordinator guard, `scope check` |
| `[[repos]]` | Retro (pull requests), fleet pull-request reader (at most 20), coordinator guard, `scope check` |
| `[[lanes]]` | Coordinator guard, fleet tick leads, `scope lanes` |
| `[[initiatives]]`, `out_of_scope` | `scope check`, `roadmap` |
| `plan` | `scope check` prints it |

Each tool names the program:

| Tool | Where |
| --- | --- |
| Coordinator guard | `coordinator check --program P`; `[coordinator]` keeps only `state_path` |
| Fleet and fleet tick | `[fleet].program = "P"` |
| Retro | `"program": "P"` in the retro file, or `retro snapshot --program P` |
| Cadence | `"program": "P"` on each job; `cadence due --program P` |
| Team metrics exporter | `"program": "P"` on each scope |

The coordinator guard keeps two revisions of the scope file. The adoption
revision covers the program name, the coordinator and the set of lane
addresses; changing it ends the adoption baseline. The membership revision
covers `linear_team`, the projects and the repositories. Changing either one
discards the cached report and restarts idle runs. A membership edit keeps the
adoption baseline.

### Check lanes against the relay

```bash
ix-board scope lanes --program EXAMPLE
```

`scope lanes` reads the relay registry. It lists sessions registered in the
program's Herdr workspace that are neither a lane nor a role. It also lists
lanes that have no registration. It exits zero only when both lists are empty.
If the relay registry cannot be read in full, it reports an error.

### Move from the old keys

The tools refuse the old keys. Each error names the key and its new place.
Move them by hand on every host that runs ix-board, and install the new binary
in the same step:

1. Write the scope file, or add the new fields to the existing one. Each host
   needs the scope file at the path its registry entry names.
2. Replace `[coordinator.programs.P]` with `[programs.P]`. Keep `scope` and
   `enforce`. Move `coordinator` to the scope file.
3. In `[fleet]`, remove `team_keys`, `saturation_projects` and
   `github_repositories`. Add `program = "P"`. Put missing projects under
   `[[projects]]` and missing repositories under `[[repos]]`.
4. In `[fleet_tick]`, remove `orchestrator`, `minder`, `leads` and `planners`.
   Set `orchestrator`, `coordinator` and `planner` in the scope file. The
   coordinator is the minder and the lead of every lane.
5. In each retro file, replace `team`, `linear_teams`, `projects`, `repos`,
   `herdr_teams` and `relay_leads` with `"program": "P"`. The store stays under
   the program name in lower case, so existing history carries over.
6. In the cadence manifest, remove `team` from each job. Change
   `retro snapshot --team T` and `retro delta --team T` to `--program P`. Runs
   are kept under the program name in lower case, so job history carries over.
7. In the exporter configuration, add `"program": "P"` to each scope. Remove
   `leads`, `herdr_teams` and `selectors.team`.
8. Re-render the scheduler units, because `cadence due` no longer takes
   `--team`. On macOS run `ix-board-install-launchd --program P --force`, then
   reload each changed job with `launchctl bootout` and `launchctl bootstrap`.
   On Linux copy `deploy/systemd-user/` again and run
   `systemctl --user daemon-reload`. Edit or remove any unit you wrote by hand
   that passes `--team`.
9. Restart the team metrics exporter so it loads the new configuration.
10. Re-adopt each enforcing program with `ix-board coordinator adopt --program P`,
    as in [Establish current ownership](coordinator-guard.md#establish-current-ownership).
    The adoption revision is computed differently now, so an earlier baseline
    no longer matches, and the guard does not enforce until you adopt again.
11. Run `ix-board scope check --program P` and `ix-board scope lanes --program P`.

## roadmap

```bash
ix-board roadmap
ix-board roadmap --scope program.toml
```

`roadmap` lists initiatives with their projects. It reads Linear's project and
initiative catalogs and makes no issue requests. Each project row shows its
status and Linear's progress percentage, plus leaf task counts when the local
cache holds an issue snapshot. A shared project is listed once, under its
primary initiative, with its other initiatives noted. The report also names
projects without an initiative and initiatives without projects. With `--scope`,
it covers only the declared initiatives and projects, and it reports projects
missing from the file and mismatches between the file and Linear's initiative
memberships. Without `--scope`, it covers the whole workspace.

With `--json`, every initiative and project entry carries `id` (the Linear UUID)
and `identifier` (the Linear slug, or null). Each initiative also carries
`member_project_ids`, the UUIDs of all its member projects, including projects
whose row is listed under another initiative. A program that holds an initiative
UUID can therefore find its projects and their counts in one call:

```bash
ix-board --json roadmap | jq '.result
  | [.initiatives[].projects[], .unplaced_projects[]] as $rows
  | .initiatives[]
  | select(.id == "<initiative UUID>")
  | .member_project_ids as $members
  | $rows[] | select(.id as $id | $members | index($id))
  | {id, identifier, name, done, total}'
```

`done`, `total`, `open` and `canceled` count leaf tasks the way `focus status`
does. `counts_source` and `counts_observed_at` say where they came from and when
those issues were read. `roadmap` never reads issues itself, so run a focus
command first, or again when the counts are older than you want. Without a cached
issue snapshot, or for a project the snapshot does not hold, the counts are null
and `counts_unavailable_reason` says why. The slug is output only; selectors do
not accept it.

```text
QSL Core
  QSL Compiler, Runtime & Tooling | Started | progress 62.0% | source linear_native | observed 2026-10-28T09:12:03Z | leaf tasks done 52/83, open 31, canceled 4 (issues observed 2026-10-28T09:10:00Z) | issue last activity: unknown (…) | project updated 2026-10-27T16:40:11Z
```

## orphans

```bash
ix-board orphans --scope program.toml
```

`orphans` lists open and completed tickets that have no project, in the teams of
the scope's projects. Canceled and duplicate tickets are left out. Each ticket
gets a suggested project, chosen by matching the ticket title to a project
identifier or name prefix, or else a project of the same team. A warning is
printed when the suggested project is not associated with the ticket's team,
because Linear rejects that move. The command makes no changes.

## chain

```bash
ix-board chain ENG-123
ix-board chain --scope program.toml
```

`chain` follows blockers across teams. With an issue, it expands that issue's
blockers. With `--scope` and no issue, it starts from every open ticket in the
scope's projects. The report lists root blockers, root blockers that have no
assignee or lane, each distinct blocker path with the state, team, assignee and
age of each ticket, and any cycles. A ticket whose blocker records are partly
unavailable keeps its path as partial evidence, and the remaining branches are
still expanded.

Traversal is bounded to 2,000 paths, 2,000 cycles and 100,000 dependency edges.
When a bound is reached, the report adds a warning and does not present the
result as complete.

## reconcile

```bash
ix-board reconcile "Project name" --scope program.toml --stale-days 14
```

`reconcile` compares a project's tickets with GitHub pull requests and
branches. Pull requests come from structured attachment URLs on the tickets;
`--scope` adds the scope's repositories to the branch search. The report has five
groups:

| Group | Meaning |
| --- | --- |
| Merged PR, ticket still open | A linked pull request merged but the ticket is not closed |
| Done without merged PR | A completed ticket with no merged pull request |
| In Progress without PR or branch | A Coding or In Progress ticket older than `--stale-days` with no pull request or matching branch |
| Stale open PR | An open pull request last updated at least `--stale-days` days ago |
| Draft PR with closed ticket | An open draft pull request attached to a closed ticket |

`--stale-days` is a positive whole number and defaults to 14. When a ticket's
attachment list is incomplete, ix-board prints a warning and leaves out the
findings that depend on a complete list.
