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
  auth           Manage the Linear API key in the operating system credential store
  next           Show the deterministic ready queue for one Linear team
  project-chunk  Return a project's goal, milestones, open tickets, and blocker layers
  search         Search structured project and issue fields
  issues         Read multiple exact Linear issues in one cached workspace request
  agents         Say whether each agent in a team's herdr workspaces is working right now
  hygiene        Inspect or clean build-host worktree output
  host           Check local host authentication and build capacity
  build          Compare build-host capacity telemetry
  fleet          Fleet lane commands
  drift          Render a deterministic drift report from versioned structured evidence
  focus          Resolve an inline Linear initiative/project/issue focus
  project        Update one of the two supported Linear project fields
  scope          Validate a program scope file against Linear and GitHub
  roadmap        List initiatives and projects with current progress and issue counts
  reconcile      Compare a project's Linear state with its linked GitHub pull requests and branches
  chain          Expand blocker chains from one issue or every open ticket in a program scope
  orphans        List unprojected open and completed tickets in the scope's project teams
  help           Print this message or the help of the given subcommand(s)

Commands:
  collect  Append one live sample per configured host without sending relay messages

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

## ix-board next

```text
Show the deterministic ready queue for one Linear team

Usage: ix-board next [OPTIONS] --team <TEAM>

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --team <TEAM>                  Linear team key
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

### Ready queue JSON

`ix-board next --team <TEAM> --json` emits a fresh ordered queue as a
bare array. Each item has string fields `project`, `identifier`, `title`,
`reason`, and `next_step` (`specify` or `coding`). Warnings go to stderr.
`next --help` lists `--json` and `--team`; it has no per-lane filter.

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

## ix-board focus

```text
Resolve an inline Linear initiative/project/issue focus

Usage: ix-board focus [OPTIONS] <COMMAND>

Commands:
  report      Emit a versioned focus record suitable for shared storage and dashboards
  expand      Expand selectors into focus issues and prerequisite layers
  status      Report project and milestone status, blockers, and ready focus issues
  plan-chunk  Prepare a bounded dependency-ordered handoff chunk for a focus
  hygiene     Report hygiene findings and changes for a focus
  help        Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board focus report

```text
Emit a versioned focus record suitable for shared storage and dashboards

Usage: ix-board focus report [OPTIONS]

Options:
      --initiative <INITIATIVES>
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>
      --issue <ISSUES>
      --closed-since <CLOSED_SINCE>  Report closures and PR events inside this window (for example 90m, 48h) [default: 48h]
  -h, --help                         Print help
```

## ix-board focus expand

```text
Expand selectors into focus issues and prerequisite layers

Usage: ix-board focus expand [OPTIONS]

Options:
      --initiative <INITIATIVES>     Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>           Linear project UUID, identifier, or exact name; may be repeated
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>       Linear milestone UUID or exact globally unique name; may be repeated
      --issue <ISSUES>               Linear issue UUID or identifier; may be repeated
  -h, --help                         Print help
```

## ix-board focus status

```text
Report project and milestone status, blockers, and ready focus issues

Usage: ix-board focus status [OPTIONS]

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
      --work-milestone <WORK_MILESTONES>
          Limit blocker roots and ready issues to these exact milestone IDs or names; repeatable
      --closed-since <CLOSED_SINCE>
          Report closures and PR events inside this window (for example 90m, 48h) [default: 48h]
  -h, --help
          Print help
```

## ix-board focus plan-chunk

```text
Prepare a bounded dependency-ordered handoff chunk for a focus

Usage: ix-board focus plan-chunk [OPTIONS]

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
      --work-milestone <WORK_MILESTONES>
          Limit handoff roots to these exact milestone IDs or names; repeatable
      --size <SIZE>
          Maximum number of open focus issues to emit
  -h, --help
          Print help
```

## ix-board focus hygiene

```text
Report hygiene findings and changes for a focus

Usage: ix-board focus hygiene [OPTIONS]

Options:
      --initiative <INITIATIVES>     Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --project <PROJECTS>
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
      --milestone <MILESTONES>
      --issue <ISSUES>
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

## ix-board scope

```text
Validate a program scope file against Linear and GitHub

Usage: ix-board scope [OPTIONS] <COMMAND>

Commands:
  check  Check listed records and report unplaced projects
  lanes  Compare a program's [[lanes]] with the sessions registered in its Herdr workspace
  help   Print this message or the help of the given subcommand(s)

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board scope check

```text
Check listed records and report unplaced projects

Usage: ix-board scope check [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --scope <SCOPE>                TOML program scope file
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --program <PROGRAM>            Registered program whose scope file to check
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board scope lanes

```text
Compare a program's [[lanes]] with the sessions registered in its Herdr workspace

Usage: ix-board scope lanes [OPTIONS] --program <PROGRAM>

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --program <PROGRAM>            Registered program
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --timeout <TIMEOUT>            Relay read deadline [default: 20s]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

`scope lanes` lists registered sessions in the program's Herdr workspace that are not in
`[[lanes]]`, and `[[lanes]]` entries with no registration. It exits zero only when both lists are
empty. See [Program registry](program-review.md#check-lanes-against-the-relay).

## ix-board roadmap

```text
List initiatives and projects with current progress and issue counts

Usage: ix-board roadmap [OPTIONS]

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --scope <SCOPE>                Restrict the report to the initiatives and projects in this scope file
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

## ix-board orphans

```text
List unprojected open and completed tickets in the scope's project teams

Usage: ix-board orphans [OPTIONS] --scope <SCOPE>

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --scope <SCOPE>                TOML program scope file that defines the projects and their teams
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
      --scope <SCOPE>                Program scope file; when issue is omitted, expands all open project tickets in it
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
      --scope <SCOPE>                Program scope file whose repositories should be searched for branches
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
      --idle-after <IDLE_AFTER>      Quiet time after which a ready agent counts as idle (for example 90s, 20m, 2h) [default: 20m]
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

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
ix-board hygiene check --host <HOST> [--free-floor-gb <GIB>] [--root <ROOT>] [--idle-minutes <MINUTES>]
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
ix-board hygiene clean --host <HOST> [--free-floor-gb <GIB>] [--root <ROOT>] [--idle-minutes <MINUTES>] [--apply]
```

Dry-run by default. `--apply` removes only old `target/` directories under discovered Git
clones or linked worktrees when complete process evidence proves they are unused. It also runs `git worktree prune` in each repository whose gone worktree directories are all under the root and prints `pruned <path>` for the removed records. A cadence
`hygiene` job may run `hygiene clean --apply`, so idle targets are removed on every host
without an operator.

Cleanup checks targets and worktrees owned by the invoking user. Run it as the
account that runs the builds, in a worktree root reserved for that account.
Other users' processes fall outside this evidence scope. Cleanup rechecks ownership,
process references and modification times before removal; incomplete evidence preserves the target.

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
ix-board build status --metrics-url <URL> [--policy <HOST:MAX_LOAD1:HEAVY_GATE_SLOTS>...]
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
ix-board host check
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
Classify every registered agent lane from relay, Prometheus and order evidence

Usage: ix-board fleet status [OPTIONS]
```

Emits one row per registered lane with one class: `WORKING`, `WAITING`, `IDLE`, `UNKNOWN`, `BLOCKED(reason)`, `LOOP`, `STUCK`, `STALE-ORDER`, `DEAD`, `UNREACHABLE` or `PAUSED` (FR-034). Relay data (registry, activity, receipts) is read from Redis through relay-core using the standard ix-relay settings; watcher series are read from the Prometheus HTTP API at `IX_PROMETHEUS_URL` or `[fleet] prometheus_url`. The working window, `max_tool_runtime` and `no_events_after` come from the relay `ix.fleet.config` series and cannot be set locally. Without a Prometheus URL, or when it cannot be read, hook evidence still classes the lanes with the documented relay defaults (working window 10m, `max_tool_runtime` 2h, `no_events_after` 30m); those rows carry `thresholds_defaulted` and one defect names the remedy. The output also lists lanes total, working and not working (UNREACHABLE counts as not working) per host. Weak signals from herdr are not wired yet (SWM-264). `no_events` fires only for a lane whose newest event is not `stop`, `idle`, `session_end` or `blocked`. A defect `observed_ms` is the run time; `first_seen_ms` is the relay time of the run that first saw it, read from the fleet ledger (see below), and is absent when the ledger could not be written or the defect was first seen in a run whose relay could not be read. The hosts covered by `fleet saturation` and `fleet tick` are the hosts that have lanes in the relay registry plus any `[fleet] hosts`; `hosts` is an optional extra and may stay unset. `[fleet]` also accepts `lanes`, `hosts`, `loop_stops`, `dead_after_secs`, `max_clock_skew_secs`, `push_interval_secs`, `host_timeout_secs` and the ledger keys listed under `ix-board fleet ledger query`.

Exit status is 0 when the relay is readable and at least one lane row was produced, including reports with defects. Defects set `complete` to false and name the affected sources and lanes. An unreadable relay or failed report with no rows exits 1. A refused `[fleet]` configuration exits 3. `STALE-ORDER` reads the relay's expired un-acted orders per lane address. The relay applies the order deadline; an order that expired without a `Delivered` receipt is `timed_out`. Unreadable, truncated, skipped or uninitialized receipt history remains a source defect. An expired order whose recipient has left the verified registry is a `destination_gone` notice. `fleet status` itself does not settle orders a Codex lane never confirms; `coordinator check` settles them with later evidence from the same session (see [Coordinator guard](coordinator-guard.md#orders-the-relay-cannot-confirm)).

A lane is `PAUSED` while an operator pause set with `agent-msg work pause --lane` is in force. The pause decides the class whatever the other evidence says. The row shows when the pause ends, who set it and why: `PAUSED  paused until_ms=1764990000000 by=draco:qsl:plan: quota resets at 18:00`. Its evidence names the class the other evidence gave. An expired pause is not read. `fleet tick` resends no expired order to a `PAUSED` lane, and `fleet saturation` counts it as capacity no more than a `DEAD` or `UNREACHABLE` lane.

Each row also shows the lane focus set with `agent-msg focus`, read only when the session that set it is still at the lane, as `focus=ticket:SWM-756`. `branch_focus` is the ticket named by the lane's branch or worktree. When the focus names one ticket and the branch names another, the report adds a `focus_mismatch` notice that names both. It does not pick one.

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

The top-level keys are `schema_version`, `complete`, `run_ms`, `rows`, `hosts`
and `defects`. Lane records are `.rows[]`; there is no top-level `lanes` key.
`.hosts[].lanes` counts lanes on that host.

| Field | Type | Meaning |
|---|---|---|
| `schema_version` | integer | Report format version |
| `complete` | boolean | All required sources available |
| `run_ms` | integer | Relay-clock Unix milliseconds |
| `rows` | array | Lane records |
| `hosts` | array | Host, lanes, working and not_working counts |
| `defects` | array | Source failures with reasons and scope |

Each lane row contains `lane`, `host`, `class`, nullable `reason`, nullable
`state_age_secs`, nullable `last_event_ms`, `evidence`, nullable
`compile_seconds`, nullable `focus` (from the branch), nullable `lane_focus`
(the relay focus record, without its summary), nullable `pause` (`lane`, `until_ms`,
`reason`, `by`, `at_ms`), `thresholds_defaulted` and `schema_version`. `state_age_secs` measures age of the newest relay event.
Evidence items have `source`, `item` and nullable
`ts_ms`. Defects carry `kind`, `source`, `reason`, nullable `host` and `lane`,
`observed_ms` and optional `first_seen_ms`. Newer reports also carry lane
`activity`; see [fleet activity evidence](#fleet-activity-evidence-and-hourly-self-test).

`ix-board fleet status --json` on ix-board 0.12.2 returned 50 rows, exit 1,
and this shape. Arrays are trimmed; labels are anonymized:

```json
{
  "schema_version": 1,
  "complete": false,
  "run_ms": 1795910325676,
  "rows": [{
    "lane": "host-a:project:code", "host": "host-a", "class": "IDLE",
    "reason": null, "state_age_secs": 1960, "last_event_ms": 1795908365673,
    "evidence": [{"source": "relay.activity", "item": "post_tool", "ts_ms": 1795908365673}],
    "compile_seconds": 190.0, "focus": null,
    "thresholds_defaulted": false, "schema_version": 1
  }],
  "hosts": [{"host": "host-a", "lanes": 19, "working": 11, "not_working": 8}],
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
exit 0 with `complete:false`; inspect `complete`, `defects` and `notices` alongside
the rows. An unreadable relay produces `rows:[]` with source defects and exits 1.

JSON is written to stdout. Diagnostics, including closed-registration summaries,
are written to stderr. Capture the streams separately before parsing:

```bash
ix-board fleet status --json > fleet-status.json 2> fleet-status.stderr
jq '{complete, lanes: (.rows | length), defects}' fleet-status.json
```

## ix-board fleet tick

```text
Evaluate the fleet once and emit the minder's action list; records the tick in the ledger

Usage: ix-board fleet tick [OPTIONS]

Options:
      --session <SESSION>  Address of the session running the tick, recorded with it
```

`fleet tick --json` reads `fleet status` internally and prints a deterministic, ordered action list (FR-038): `push_next_ticket`, `answer_dialog`, `escalate_block`, `escalate_stuck`, `resend_order`, `add_lane`, `escalate_stale_pr`, `investigate_lane`, `ladder_rung`, `escalate_drain`, `fix_source`, `route_dead_lane`, `route_idle_lane` and `need_ready_tickets`, each with `id`, `target`, `reason`, `severity`, `due_by`, `condition_started_at`, evidence and kind-specific `detail`, sorted by severity, subject and kind. An action id stays the same while its condition persists. Each tick commits one `tick` row, one `lane_tick` row per lane (source `tick`) and the `action` rows to the ledger; it makes no relay, Linear or GitHub write. A tick that cannot evaluate (the relay cannot be read) prints an error, exits 4 and commits nothing; a tick with source defects exits 1 after printing the list.

The in-fleet ladder: a condition's own action is rung 0, sent in the tick that first emits it. While it persists the tick emits `ladder_rung` actions to the worker (rung 1), the lane's lead (rung 2) and the orchestrator (rung 3) in the first tick at or after 1, 2 and 3 tick intervals. A lane in BLOCKED never gets rung 1. A lane with no configured lead makes the orchestrator the owner (reason `lead_unresolved`) and rung 3 goes out with rung 2's time. The tick never addresses the owner.

Settings come from the `[fleet_tick]` table: `stale_pr_after_secs` (default 3h), `drain_cap_secs` (4h), `drain_build_window_secs` (default 5m), `standing_orders_path`, `default_busy_target` (0.85), and the tables `busy_targets` and `lane_capacity`. `tick_interval_secs` stays under `[fleet]`. The orchestrator, minder, lane leads and project planners come from the program named by `[fleet].program`: the scope file's `orchestrator`, its `coordinator` as minder and lead of every `[[lanes]]` entry, and its `planner` for every project. See [Program registry](program-review.md#program-registry).

Sources: the FR-072 assignment lists are read through relay-core; a list that fails to read is a source defect (`tick.assignments`) routed as `fix_source` in the same tick. Host busy ratio comes from `ix_fleet_host_busy_ratio{host}` in the same bounded per-host watcher read used by `fleet status`. A missing, invalid, duplicate or older-than-two-push-interval ratio creates a host-scoped `prometheus.host_busy` defect and disables only that host; the tick does not reread Prometheus for ratios. Ready unassigned work (SWM-212) remains a named seam, so live `add_lane` still waits for its `ready_work()` reader; SWM-281 does not start SWM-212. Lane pull-request activity (SWM-282) remains a named seam until its reader lands. `need_ready_tickets` reads live saturation and writes one action row per owning planner project, including `project`, `requested_count`, and the existing `emitted_at` / `resolved_at` relay timestamps. A source defect becomes `fix_source` in the tick in which it first appears. `investigate_lane` goes to the lead, not the lane, when the lane is BLOCKED. A lane with an expired order gets `resend_order` and no `push_next_ticket` until the order flag clears. A DEAD lane and an IDLE lane with an empty FR-072 list emit `route_dead_lane` and `route_idle_lane` to the orchestrator. Without `--session` the caller is resolved through the relay from `HERDR_PANE_ID` and this machine's registration. Each tick first completes the pending `fleet assign` rows, the same step `fleet status` takes, and sets `executed_at` of a `push_next_ticket` when the lane works with its derived focus on the pushed ticket. A defect belongs to the run that reads its source: `fleet status` never closes the `tick.*` defects a tick raises. `answer_dialog` depends on the SWM-226 standing-order file: its machine-readable format is not specified, so a readable file lets the tick emit `answer_dialog` for a BLOCKED(dialog) or a `queued_question` with the relay reason and no order id, and a missing or unreadable file emits `escalate_block`. The exporter (`ix-team-exporter`) serves `ix_fleet_tick_timestamp_seconds` and `ix_fleet_tick_actions{kind}` from the last committed tick when its configuration sets `fleet_ledger`, and omits them when that tick is older than twice `fleet_tick_interval_seconds`.

Tick defaults to a 30-second total deadline; `--timeout 1m` changes it. Fact sources run concurrently with individual bounds capped at one sixth of the deadline. Completed facts survive another source timing out. Incomplete sources appear in `unavailable` and generate source defects. Deadline and partial results exit 1; early failures preserve their defined error code and return JSON when requested. A deadline cancels the tick process group. `tick_id=0` means no result was acknowledged; inspect the ledger for a transaction committed before cancellation.

Status and tick use the same class rules and retain source failures alongside activity evidence.

| Class | Evidence | Minder response |
| --- | --- | --- |
| `WORKING` | Recent hooks, owned completions or branch progress | Continue work |
| `WAITING` | Owned running/queued builds, live workers, monitors or named dependencies | Preserve assignment |
| `IDLE` | Current prompt; readable empty build and worker sources | Assign work |
| `UNKNOWN` | Current lane work sources unavailable | Repair source |
| `BLOCKED` | Resolved permission, question, login or usage limit | Resolve block |
| `LOOP` | Repeated identical stops without prompt, tool or artifact progress | Investigate repetition |
| `STUCK` | Open tool past runtime limit | Investigate tool |
| `STALE-ORDER` | Recorded expired acknowledgement | Check order |
| `DEAD` | Session ended or established lane absence | Route lane |
| `UNREACHABLE` | Current host probe failed; no positive owned work evidence | Repair access |

Each lane exposes hook silence age, owned running/queued counts, admission reasons and current worker activity in its reason or evidence. Queued-only lanes use `WAITING` with `build_admission_wait`, including admission-held queues. An expired watcher heartbeat or old `state_age_secs` remains a source defect. `wait_loop` alone means `WAITING`. A prompt waiting on a named merge/build also means `WAITING`. Parent hook silence cannot trigger idle actions while owned work runs.

## ix-board fleet assign

```text
Send a lane its ordered tickets as a relay order, store the list, and wait for the outcome

Usage: ix-board fleet assign [OPTIONS] <LANE> <TICKETS>...

Arguments:
  <LANE>        Lane address server:workspace:tab
  <TICKETS>...  Ticket identifiers in order; the first is the expected ticket

Options:
      --deadline <DEADLINE>  Acknowledgement deadline (for example 90s, 5m) [default: 5m]
      --json                 Emit machine-readable JSON on stdout instead of human-readable text
  -h, --help                 Print help
```

Reads each ticket (identifier, title, state, description with its acceptance criteria) from the Linear cache, sends the exact text to the lane as one relay order with the acknowledgement deadline and `--expect-ticket` set to the first ticket, and only after the relay accepts the order writes the ordered list for the lane address through the ix-relay assignment list (FR-072), carrying the order id. A later `assign` replaces the list. Nothing is written to `PLAN-*.md`.

The caller needs the orchestrator role: `[assign] orchestrator = true` in the ix-relay `config.toml`. The command refuses, before any send: tickets that are unreadable, Done, Canceled, Duplicate, merged or named twice; a ticket another lane already holds (the lane is named); the caller's own lane; an unknown lane; a lane on a host whose registry lease expired (`host_registry_stale`); a lane without exactly one registered session (`no_recipient`); a first ticket id over 64 bytes; an order body over the relay limit of 4096 bytes (assign fewer tickets) or holding an unsafe character.

The command waits until the deadline and prints one result. `confirmed`: the lane's focus, derived from the branch or worktree directory of its hook events after the order was queued (FR-037), is the first ticket before the deadline. `acted_not_focused`: the session acted but its focus is another ticket. `ack_expired`: delivered, no action by the deadline. `timed_out`: never delivered. The report carries `order_id`, `expect_ticket`, `sent_at_ms`, `deadline_at_ms`, `result`, `result_at_ms`, `confirm_latency_s` (whole seconds; absent unless confirmed), `focus_at_deadline`, `list_version`, `previous_tickets`, `list_write_error` and `defects`. Relay reads that fail while waiting are retried and reported as a `relay_read_errors` defect.

Each assignment is one `assignment_history` row in the fleet ledger: written `pending` before the send, completed with the order, and completed with the result. `fleet status` completes rows left `pending` by a killed command and fills `focus_at_deadline` of rows confirmed before their deadline. The focus reads Linear team keys from branch and directory names: the `linear_team` of the program named by `[fleet].program` (see [Program registry](program-review.md#program-registry)), and always the keys of the assigned tickets. `[fleet]` accepts `focus_window_secs` (default 600).

Exit status: 0 for `confirmed`. 1 for `acted_not_focused`, `ack_expired` or `timed_out`. 3 for a refusal of the request or configuration. 4 for an operational failure: the relay cannot be connected, the send fails, the list write fails after the accepted send (the report names the order), or a ledger write fails (`ledger_unwritable`).

## ix-board fleet ledger query

```text
Print the rows of one ledger view without writing

Usage: ix-board fleet ledger query [OPTIONS] <VIEW>

Arguments:
  <VIEW>  View name, for example idle_minutes or defect_rows

Options:
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --since <SINCE>                Only rows within this window before the newest run (for example 90s, 20m, 4h)
```

`fleet status` appends each run to a schema-versioned SQLite ledger (FR-039): a run record, one `lane_tick` row per lane (class, reason, evidence, relay time of the run), per-host lane counts, and the defects with their first-seen and close times. `fleet ledger query` reads it without writing, locking or migrating. Queryable views: `idle_minutes`, `idle_lane_with_ready_work_ticks`, `lanes_with_ready_work`, `idle_lane_episodes_with_ready_work`, `idle_lane_episode_with_ready_work_max`, `defect_rows`, `idle_capacity_minutes_with_ready_work`, `time_to_action_p90`, `missed_idle_minutes`, `detection_to_action_p90`, `assignment_confirm_latency_p90`, `drift_lane_minutes_share`, `blocked_lane_minutes`, `idle_lane_minutes_during_build_pause`, `need_ready_tickets_actions`, `need_ready_tickets_due`, `need_ready_tickets_without_planner_order`, `lane_orders_due`, `lane_orders_not_taken_up`, `failed_probe_ticks` and `probe_failure_without_routed_defect`. `--json` prints `{"view", "since_ms", "rows"}`; text prints one `column=value` line per row. `--since` is measured back from the newest run on the relay clock, never the local clock, and views without a time column (`idle_lane_episode_with_ready_work_max`) refuse it. Ready-work and remaining-assignment measures carry forward only across short gaps; capacity views return NULL and available=0 with a reason whenever sources are unknown. `time_to_action_p90`, `detection_to_action_p90` and `assignment_confirm_latency_p90` report a null p90 and a non-zero `unbounded_count` when a population includes an uncompleted action or assignment. The pause view reports `available=0` and `unavailable_reason=no pause producer`. Order views use ix-relay's bounded all-orders API and preserve the stored `state` and `expired` flag. They report `available=0` with the source reason unless every page is complete, has `skipped=0`, covers the requested confirmed window and obeys the cursor contract. The API page contains `orders`, `truncated`, `next_cursor`, `window`, `limit`, `oldest_available_at`, `complete`, `incomplete_reason` and `skipped`; rows contain `deadline_at`, verbatim `state` and `expired`. ix-board consumes ix-relay PR #68's `orders_complete_since` boundary: `agent-msg orders coverage confirm` asserts that every order-sending host is running an index-writing version, `show` reads the Redis-time boundary, and `clear` removes the assertion before a rollback. Before confirmation, `oldest_available_at` is null and order views remain unavailable. After confirmation the boundary is max(index start, confirmation time, eight-day retention floor); orders sent and closed entirely by older code before that boundary cannot be detected. All stored times are relay server time; a run whose relay could not be read stores the host clock in `host_ms` with `relay_unavailable`, writes no lane rows, closes no defects and prunes nothing.

`fleet ledger route-defect <defect-id> <ticket>` records a ticket for an open probe defect. It reads the current relay server time itself; closed, absent, already-routed and non-probe defects are refused.

Additional queryable role views: `plan_coverage_gap_rows`, `plan_coverage_gap_open_cycles_max`, `short_queue_open_cycles_max`, `drift_findings`, `drift_finding_open_cycles_max`, `assignments_sent`, `unconfirmed_assign_results`, `unconfirmed_assignments_without_followup`, `assignment_confirm_latency_max`, `ladder_rungs_emitted`, `escalation_rung`, `orchestrator_rungs_emitted`, `orchestrator_rung_open_cycles_max`, `escalation_rung_send_latency_max`, `escalation_rungs_suppressed`, `add_lane_action_open_cycles_max`, `investigate_lane_actions`, `push_next_ticket_actions`, `answer_dialog_actions`, `escalate_block_actions`, `add_lane_actions`, `investigate_lane_unexecuted_ticks`, `minder_addressed_actions`, `tick_actions_unexecuted_by_minder`, `minder_turns_without_committed_tick`, `minder_orders_unconfirmed_at_deadline`, `unconfirmed_orders_not_resent_or_escalated`, `cycle_events`, `dialog_answer_violations`, `answer_dialog_latency_max`, `lane_tick_rows`, `lane_span` and `cycle_missed`.

The ledger lives at `IX_BOARD_LEDGER_PATH`, else `[fleet] ledger_path`, else `$XDG_STATE_HOME/ix-board/fleet-ledger.sqlite3` (`~/.local/state/ix-board/fleet-ledger.sqlite3`). A path inside a git work tree, or on a network filesystem (NFS, SMB/CIFS, 9p, a WSL `/mnt/<drive>` path, a Windows UNC share), is refused. Writers take an exclusive lock on `<ledger>.lock` and wait up to `ledger_lock_wait_secs`; on Windows a lock file whose process has exited is broken. A ledger of a newer schema version is refused without a change; version 1 through 5 ledgers migrate additively to the current version in a transaction. `[fleet]` ledger keys: `ledger_path`, `ledger_retention_days` (default 30; closed and point-in-time rows older than this are pruned, open rows never), `ledger_lock_wait_secs` (default 10), `tick_interval_secs` (default 300), `cycle_interval_secs` (default 600) and `grace_secs` (default cycle plus tick). The tick and cycle intervals and grace are stored on each run, so a changed value applies to later runs only.

When the ledger cannot be opened or written, `fleet status` still prints the report and adds one `ledger_unwritable` defect carrying the reason. The report exits 0 while the relay is readable and lane rows remain usable; a failed report with no rows exits 1. An unknown view, a missing ledger or `--since` on an untimed view exits 3.

## ix-board fleet saturation

```text
Compute build-slot demand and the ready-ticket buffer from live fleet sources

Usage: ix-board fleet saturation [OPTIONS]

Options:
      --json  Emit machine-readable JSON on stdout instead of human-readable text
```

Set `[fleet].program` to a registered program. Its `[[projects]]` are counted toward the
ready buffer, its planner owns every project, and its `[[repos]]` (at most 20) enable
title/branch matching for unattached open PRs. See
[Program registry](program-review.md#program-registry). Configure
`[fleet.capacity_limits.<host>].build_slots` with the interim sustainable
build-slot supply and optional `[fleet.capacity_limits.<host>].lane_capacity` limits. Duty uses the relay
watcher compiler counter and lane-presence samples over the configured window; incomplete
coverage is unavailable with a reason. A positive project deficit emits a `need_ready_tickets`
tick action and stores `project`, `requested_count`, `emitted_at` and `resolved_at` in the
action ledger row. The read-only command does not collect history; install the included
900-second LaunchAgent on the collector host to run `fleet saturation collect` independently
of panel reads.
This command replaces no `_lead-bin` script.

## ix-board fleet capacity

```text
Read and record capacity discovery history

Usage: ix-board fleet capacity <COMMAND>

Commands:
  status  Print host state, discovery runs, measured steps and sustainable-level history
  start   Open a host discovery run
  step    Record a held lane count and its ramp-up boundary
  window  Measure and persist the open hold from live Prometheus, Linear and GitHub sources
  end     Close a discovery run and record a supported level
  drain   Mark a lane draining and apply the supported step-down cool-off
  remove  Record an orchestrator-directed lane removal
```

Every timestamp argument is relay-clock milliseconds. `step` requires `--lanes`,
`--lane-added-at-ms` and `--rampup-end-ms`; `--repeat-of` repeats an invalid hold at its
original step number. `step` records the hold and ramp-up
boundary; the orchestrator remains responsible for adding and removing lanes. Library callers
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
ix-board retro snapshot [OPTIONS] (--config <CONFIG> | --program <PROGRAM>)

Options:
      --config <CONFIG>    JSON retro configuration file
      --program <PROGRAM>  Registered program, read with no retro file from the program registry
      --window <WINDOW>  Trailing window: seconds, minutes, hours or days (90s, 20m, 4h, 2d) [default: 24h]
      --json             Emit the stored record as JSON on stdout
```

The command exits zero when it appends a record, even if some metrics are unavailable; their
ids are listed on stderr. It exits non-zero and appends nothing when the configuration is
invalid or the store path is refused.

## ix-board retro delta

Compares the latest snapshot with the previous one and the baseline, reading only the store. See
[delta](retro.md#delta).

```text
ix-board retro delta [OPTIONS] (--config <CONFIG> | --program <PROGRAM>)

Options:
      --config <CONFIG>              JSON retro configuration file
      --program <PROGRAM>            Registered program, read with no retro file from the program registry
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --notify                       Send stored delta defects to cadence alert_recipient
      --manifest <MANIFEST>          Cadence manifest carrying alert_recipient (used by --notify)
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
  -h, --help                         Print help
```

With fewer than two snapshots the command reports that no delta exists and exits zero. A
`baseline_taken_at` that matches no record stops it with an error naming the value. Defects
are included in JSON and text output; they are sent only when `--notify` is supplied.

## ix-board retro backfill

Appends one record per UTC day from Linear and GitHub history. See [backfill](retro.md#backfill).

```text
ix-board retro backfill [OPTIONS] --config <CONFIG> --since <SINCE>

Options:
      --config <CONFIG>              JSON retro configuration file
      --since <SINCE>                First UTC day, YYYY-MM-DD
      --until <UNTIL>                Last UTC day, YYYY-MM-DD; defaults to the last complete UTC day
      --window <WINDOW>              Trailing window for window metrics: seconds, minutes, hours or days (90s, 20m, 4h, 2d) [default: 24h]
      --json                         Emit machine-readable JSON on stdout instead of human-readable text
      --diagnostics-format <FORMAT>  Diagnostic stream format on stderr [default: human]
      --color <WHEN>                 Colorize human diagnostics on stderr: auto (TTY only), always, or never [default: auto]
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
`FocusStatus`, `FocusRecord`, `FocusHygieneReport` or `FocusPlanChunk`. The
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

## Fleet activity evidence and hourly self-test

`ix-board fleet status` prints an evidence verdict before the legacy hook class:
`VERIFIED-WORKING`, `SUSPECT`, `IDLE-CONFIRMED` or `UNKNOWN`. JSON schema 2 adds
`rows[].activity` with the verdict, `long_wait`, evidence phrases and nullable source
observations. A repeated normalized tail marks execution or wait output stale; a repeated
prompt remains idle. Working timer ticks do not count as changed output. Fingerprints
and change/wait times persist in `fleet-activity.sqlite3` beside the fleet ledger.

Configure access and policy in the ix-board config:

```toml
[fleet]
hosts = ["host-a", "host-b"]

[fleet.activity]
working_without_progress_secs = 2700
long_wait_secs = 3600
recent_build_secs = 1800
extended_build_secs = 3600
unreported_branch_secs = 3600
recipient = "host-a:team:arch"

[fleet.activity.hosts]
host-a = "local"
host-b = "builder@host-b.example"

[fleet.activity.owners]
"host-b:team:lane-a" = "builder@host-b:ticket-worktree"

[fleet.activity.linear_users]
"host-b:team:lane-a" = "lane-exclusive-native-linear-user-id"
```

Enabled Herdr machine profiles supply access when no activity host override exists.
Host collection uses current Herdr topology over the configured Secure Shell (SSH) target even when
the relay registry is stale. Stale registry warnings remain visible. A configured
`fleet.capacity_limits.<host>.build_slots` is an interim limit and adds `interim_mode`.

Build attribution defaults to the complete lane address, compared without case sensitivity.
The `owners` table maps an existing ix-build owner to its lane when the formats differ.
Linear attribution requires a lane-exclusive author ID; a shared human account cannot
prove which lane wrote a comment. Missing mappings remain unknown. GitHub failures also
remain unknown. A verified working verdict requires readable evidence sources.

`ix-board fleet self-test` recollects pane, build and branch evidence and compares each lane
with the status report. It sends mismatches and incomplete observations to `recipient`.
It exits 0 for agreement, 1 for mismatches, and 2 for incomplete evidence, a missing
recipient or failed notification. `cadence run fleet-self-test` preserves those codes.

New cadence manifests include this job hourly. Existing manifests can add the job from
[the example manifest](../examples/fleet-self-test.json). The generic LaunchAgent installer
stages the hourly `self-test` plist. For systemd, use the `fleet-self-test` instance and
[its hourly timer override](../deploy/systemd-user/ix-board-cadence@fleet-self-test.timer.d/interval.conf).
