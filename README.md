# ix-board

ix-board is a command-line tool that reads a Linear workspace and answers
planning questions from its structured data.

It reports the ready queue for a team, status and hygiene for a chosen scope,
and program reviews across initiatives, projects and GitHub pull requests. It
reads workflow states, priorities, orders and blocker relations, and treats
ticket descriptions and comments as data. Team leads and planners use the CLI
directly or through the ix-board plugin for Claude Code and Codex.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark.svg">
  <img alt="ix-board reads Linear into a SQLite snapshot that expires after 5 minutes. Four command groups read that snapshot: ready queue, scope, program review, and agents and drift. GitHub pull requests and Herdr agent panes are read directly by the commands that need them. Every command prints text or JSON, and the Claude Code and Codex plugin skills read the JSON." src="docs/images/overview-light.svg">
</picture>

> **Status: early alpha.** The commands, their output and the JSON schemas are
> still changing. Expect breaking changes.

## Install

Install the CLI from source:

```bash
cargo +1.100.0 install --git https://github.com/agent-ix/ix-board --branch main --locked
```

Save a Linear API key in the operating system credential store:

```bash
ix-board auth login
ix-board auth status
```

`LINEAR_API_KEY` overrides the saved key. For scripts, pipe the key to
`ix-board auth login --stdin`. Commands that read GitHub need `GITHUB_TOKEN`,
`GH_TOKEN` or the `gh` CLI. [Setup](docs/setup.md) lists which command uses which.

Install the plugin from the Agent IX marketplace. In Claude Code:

```text
/plugin marketplace add agent-ix/agent-plugins
/plugin install ix-board@agent-ix
```

In Codex:

```bash
codex plugin marketplace add agent-ix/agent-plugins
codex plugin add ix-board@agent-ix
```

Start a new agent session so the skills load. If a command fails or a skill is
missing, see the [setup guide](docs/setup.md).

## Usage

Each command group has one example here. [docs/cli-reference.md](docs/cli-reference.md)
lists every command and flag.

```bash
ix-board next --program P                      # ready work in the stored program scope
ix-board next --team ENG                       # discovery across the Linear team
ix-board project-chunk "Project name"          # goal, milestones, open tickets, blocker layers
ix-board search "dependency graph"             # search projects and issues
ix-board issues ENG-12 ENG-13                  # exact states for several issues
ix-board scope status --initiative "Initiative name"
ix-board scope hygiene --project "Project name"
ix-board scope plan --project "Project name" --size 5
ix-board scope set --program QSL "Initiative name" QSL-12
ix-board program show QSL
ix-board program check QSL
ix-board roadmap --program QSL
ix-board reconcile "Project name" --program QSL
ix-board agents "Team name"
ix-board coordinator check --program QSL --json
ix-board drift --config drift-config.json --evidence drift-evidence.json
```

Add `--json` to any command for machine-readable output. The option goes before
or after the subcommand.

[Coordinator guard setup](docs/coordinator-guard.md) connects that one worker check
to Claude's Stop hook, with persistent cooldowns, reminder budgets and scoped no-work handling.

## Ready queue

`ix-board next --team <KEY>` lists the tickets a team can start next, in order,
with the reason for each position.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/ready-queue-dark.svg">
  <img alt="A ticket is ready when its project is Started, its spec state is Backlog, Specify or Specced, and every ticket in its chain of blockers is Completed. A blocker that is still in progress or Canceled keeps a ticket out. Ready tickets are ordered by project priority, project order, ticket priority, ticket order, then identifier." src="docs/images/ready-queue-light.svg">
</picture>

A ticket is ready when all of these hold:

- Its project has status `Started`. Tickets in `Paused` projects are excluded.
- Its state is `Backlog` or `Specify` (next step Specify) or `Specced` (next
  step Coding). Tickets in Coding or Review are not listed.
- Every ticket in its recursive `blocked-by` chain is `Completed`, including
  tickets from other teams. A canceled blocker stays unresolved.

[How it works](docs/how-it-works.md) describes the rules and the cache.

## Scope

A scope is an ordered list of initiatives, projects and tickets. A program keeps
one in its program document and a lane keeps its own; both live in ix-relay; set either with `ix-board
scope set`. Reports take a stored scope (`--program`, `--lane`) or inline
selectors, and read the resulting issue set and its blocker layers.

A separate workstream (a second set of work for the same coordinator) is a
separate program: `ix-board program create …`, then `ix-board scope set
--program …`. Never start sessions or tabs for it. The factory panel shows the
caller's program scope, so "set the factory panel to X" means `ix-board scope
set --program P X`.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/scope-dark.svg">
  <img alt="A scope is a union of initiative, project, milestone and issue selectors. ix-board resolves it to a deduplicated set of issues with their blocker layers. The status, hygiene, plan and expand commands read that set." src="docs/images/scope-light.svg">
</picture>

| Command | Output |
| --- | --- |
| `scope status` | Progress by project and milestone, blocked and stalled counts, blockers, and ready issues |
| `scope hygiene` | Missing scope, overdue milestones, pull request mismatches, stale issues, near-duplicate titles, and changes since the last report |
| `scope plan` | Open issues in dependency order with readiness and acceptance criteria |
| `scope expand` | The resolved issues and blocker layers |

| `scope set`, `show`, `clear`, `resolve` | Store, read and remove a program or lane scope |

See [scope](docs/scope.md) for the selector grammar and report contents.

`ix-board host check` runs a no-argument local authentication, ix-build
capacity, and process check. See [host check](docs/host-check.md) for cadence
configuration and the `_lead-bin` migration map.

## Program review

Program review commands take a program (`--program P`). A program is one document in
ix-relay that lists its initiatives, projects, repositories and lanes; it holds names
only, and counts come from live data.

| Command | Question |
| --- | --- |
| `program check` | Do the listed initiatives, projects and repositories exist, and which projects are unplaced? |
| `roadmap` | What is each project's progress and last activity? |
| `orphans` | Which open and completed tickets have no project? |
| `chain` | What blocks this ticket or program, across teams? |
| `reconcile` | Where do a project's tickets disagree with its pull requests and branches? |

See [program review](docs/program-review.md) for the file format.

## Agents and drift

`agents` reports whether each agent in a team's Herdr workspaces is working,
waiting, asking, idle or at a prompt, from the same fleet engine as `fleet status`. `drift` evaluates lead activity against
configured thresholds from a versioned evidence file or live Linear data. See
[agents and drift](docs/agents-and-drift.md).

## Retro

`retro snapshot --config retro.json [--window 24h]` measures whether a team's work is
converging toward its gate tickets and appends one record of the metric catalog to
`$TEAM_RETRO_HOME/<team>/snapshots.jsonl` (default `~/.local/state/team-retro`). The store is
append-only and refuses paths inside project git work trees. A repository rooted at `HOME` permits untracked files under the XDG state/data directories. A metric whose source cannot be read,
is incomplete or is not configured is `unavailable` with a reason, never zero. See
[retro snapshot](docs/retro.md).

`retro delta --config retro.json [--json]` compares the latest snapshot with the previous one and
the baseline from the store alone, flags metrics that moved the wrong way twice in a row as
`regressing`, and prints no combined score. `retro backfill --config retro.json --since
2026-11-01 [--until 2026-11-06]` appends one record per UTC day from pull-request and Linear
history, so a baseline exists before the first snapshot; metrics that history cannot supply are
`unavailable: not reconstructible`. See [delta](docs/retro.md#delta) and
[backfill](docs/retro.md#backfill). The dev-team `team-retro` skill runs these commands on a schedule.

## Project controls

Two commands write to Linear. They change a project's status or priority and
nothing else.

```bash
ix-board project set-status "ENG-P1" Paused
ix-board project set-priority "ENG-P1" 2
```

Priority values are `0` no priority, `1` urgent, `2` high, `3` medium and `4`
low.

## Plugin skills

| Skill | Use |
| --- | --- |
| `ix-board-planning` | Ready queues, project context, blockers and program review |
| `scope-status` | Progress, blockers and ready work for a scope |
| `scope-hygiene` | Findings and changes since the last report |
| `plan-chunk` | An ordered handoff for the next lead |
| `coordinator-guard` | Worker obligations of a configured coordinator |
| `ix-board-alpha-feedback` | Recording verified bugs and gaps |

## Code-lead fixture preflight

The disposable A–E checks share one native fixture setup. Run `ix-board-lead-eval fixture preflight CONFIG` to verify prerequisites with zero lead launches, `fixture dry CONFIG` to exercise the real launch and Fleet delivery with scoring disabled, and `fixture run CONFIG` to measure. A failed preflight names the exact condition and prevents launch. Saved-evidence checks and read-only checks of already-running lanes need no disposable launch.

| Precondition | Evidence required | Previous stop it covers |
| --- | --- | --- |
| `executable_pins` | SHA-256 of the approved Board, Relay CLI and watcher, and stock launcher. | The qv2pre4 cohort used Relay before protected Fleet turn evidence. |
| `private_codex_home` | The fixture's owner-private Codex home and config are visible to the stock provider. | Early B dry runs could not verify the private `CODEX_HOME`. |
| `codex_folder_trust` | Codex trusts the exact fixture checkout. | The early delayed probe stopped in the launcher before the stock shell was ready. |
| `codex_hook_review` | The stock provider reports the exact generated hook identities, commands, and trust hashes. | qv2pre expected five handlers from the seven-handler child-dispatch profile. |
| `private_herdr_socket` | The private run's Herdr endpoint is reachable, and the fixture commands use that endpoint. | A B dry run exceeded the Unix socket path limit. qv2pre5 read from the wrong Herdr context and selected zero live agents. |
| `writable_repository` | The exact private repository is unarchived, is registered for writable work, and the authenticated GitHub actor has push permission. | The first measured B2 registered a read-only repository purpose. |
| `tracker_gate` | A read-only SQLite snapshot seeds the run's private tracker cache. The fixture checks admission before provisioning and again before lead launch. All fixture Board processes use the private cache and refresh lock. | An exhausted Linear allowance returned `LocalWindowHeld`. A fixture's scope provisioning also held the live lanes' shared refresh lock. |
| `build_queue` | The intended ix-build state is reachable and supports the fixture's four-unit request. | The queued-wait fixture needs its own verifiable queue. Normal admission delay remains part of the measurement. |
| `fleet_epoch_route` | The private program binds the exact coordinator and lane and supports the protected Fleet assignment and receipt commands. The real epoch and receipt are checked after launch before measuring. | Earlier authentic assignments left no epoch for case adoption or no native work turn. |

After preflight, the native setup verifies the neutral turn, exact Fleet assignment epoch, case adoption, native consumption receipt, and Board lead check. A dry Fleet exercise delivers a genuine assignment, so a lead can begin work on its private fixture. Use `preflight` when the run must stop before any lead work. A wait dry run finishes the setup boundary without sending the additional measured build prompt. The delayed check requires a native `Assigned → Building` transition for the exact observed request.

## Documentation

- [How it works](docs/how-it-works.md)
- [Scope](docs/scope.md)
- [Program review](docs/program-review.md)
- [Agents and drift](docs/agents-and-drift.md)
- [Retro: snapshot, delta and backfill](docs/retro.md)
- [CLI reference](docs/cli-reference.md)
- [Setup and troubleshooting](docs/setup.md)

## Releases

Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`, which builds `ix-board`, `ix-team-exporter` and `ix-board-install-launchd` for `x86_64-unknown-linux-gnu`. It attaches the binaries and the license in one tarball, with a `.sha256` checksum. Native Windows binaries are not published; Windows hosts use the WSL/Linux build for ix-board and exporter collection. The `aarch64-apple-darwin` asset uses the Linux archive layout and is built and attached by hand. When the release already exists, upload it with `gh release upload <tag> <tarball> <tarball>.sha256`.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Every contribution requires a signed
[CLA](CLA.md). Run `make ci` before opening a pull request.

## License

AGPL-3.0-or-later
