# Program review

Program review commands compare a program's plan with the live state of Linear
and GitHub. They read the program's document in ix-relay and are read-only.

## Programs

A program is one JSON document in ix-relay, shared by every host. The document
names the program's Linear team, Herdr workspace, roles, repositories
and lanes, and holds the program's [scope](scope.md): an ordered list of
initiative, project and ticket references. It does not hold counts, commit
hashes or versions, because those come from live data.

Create, inspect and edit programs with `ix-board program`:

```bash
ix-board program create EXAMPLE --coordinator host-a:example:lead --workspace example --linear-team EX
ix-board program lane add EXAMPLE host-b:example:lane-1
ix-board scope set --program EXAMPLE "Example initiative" --description "Example work"
ix-board program show EXAMPLE --json
ix-board program check EXAMPLE
```

`program create` writes a new document and refuses a program that exists or a
name that differs from an existing one only in case. `program delete P [--revision N]`
removes a document so a program can be created again.
`program set` changes roles, workspace, team and `--enforce`. `program lane add`
and `program lane remove` rewrite the `lanes` roster. `scope set --program`
writes `scope`. Every edit checks the document's revision and retries when
another writer changed it first. `program show` prints the program's revision, roles,
lanes, repositories and scope; without a name it shows the caller's program.

Commands that take `--program P` default to the registered program that lists
the caller in `lanes` or as `coordinator`, `orchestrator` or `planner`; if
none does, to the program whose `herdr_workspace` is the caller's Herdr
workspace. No match exits 2 (`no_program`); more than one match exits 3 and
lists the candidates. `program list --mine` shows every match.

## Program document

A full program document, also in
[examples/program/example.json](../examples/program/example.json):

```json
{
  "version": 1,
  "program": "EXAMPLE",
  "enforce": false,
  "linear_team": "EX",
  "herdr_workspace": "example",
  "coordinator": "host-a:example:lead",
  "orchestrator": "host-a:example:orchestrator",
  "planner": "host-a:example:plan",
  "scope": {
    "refs": [
      {
        "kind": "initiative",
        "id": "00000000-0000-4000-8000-000000000001",
        "label": "Example initiative"
      }
    ],
    "description": "The example initiative",
    "set_by": "host-a:example:orchestrator",
    "set_at_ms": 1765152000000
  },
  "repos": [
    {"name": "example-org/example-service", "purpose": "Service code"},
    {"name": "example-org/example-spec", "purpose": "Specification"}
  ],
  "lanes": [
    {"address": "host-b:example:lane-1", "slots": 2},
    {"address": "host-c:example:lane-2"}
  ]
}
```

| Key | Meaning |
| --- | --- |
| `version` | Always `1`. Any other value, or none, is refused with a message to recreate the program with the program commands |
| `program` | The program name; it must match the document's name in the relay |
| `enforce` | Whether the coordinator guard blocks; default `false`. Set with `program set --enforce` |
| `repos` | GitHub repositories as `owner/name`, with a one-line `purpose` |
| `lanes` | Worker lane relay addresses in `server:workspace:tab` form |
| `scope` | The program scope. Written by `ix-board scope set --program P` |

Unknown keys are rejected. Roles are `server:workspace:tab` addresses. A role
is not a worker lane, so do not list it under `lanes`. A lane may appear
only once. `slots` must be at least 1; it is checked, and nothing schedules
from it yet.

Program names are case-sensitive, as the relay compares them. The ix-board
configuration does not register programs: a `[programs.<P>]` table is refused with a
message that programs live in the relay. `program list` shows every program the relay
holds, and lists a document that fails the schema under `unreadable` with its revision
and error; a record that does not decode at all is listed there with a null revision and
the decode reason. `program delete P --revision N` removes a document, valid or not, at that
revision; `program delete P` without a revision removes only a record that does not decode.

## program check

```bash
ix-board program check EXAMPLE
```

`program check` confirms that each initiative and project reference of the
scope exists in Linear and each repository exists on GitHub. It reports projects in the scoped
initiatives that the scope does not hold. GitHub probes time out after 20
seconds and the error names the repository. The command exits non-zero when the
scope is invalid.

## Program registry

Retro, fleet, fleet tick, cadence, the team metrics exporter and the
coordinator guard take a program name. They read the program's projects,
repositories, lanes, Linear team and roles from the program document. They keep only
their own settings.

### Which tool reads which field

| Field | Read by |
| --- | --- |
| `program` | Every tool; it must match the document name. Retro stores and cadence runs are kept under the name in lower case |
| `linear_team` | Retro (Linear team), fleet (team keys), coordinator guard (team keys), exporter (team selector) |
| `herdr_workspace` | Program selection, retro (utilization), exporter (workspace), `program lane list` |
| `coordinator` | Coordinator guard, fleet tick (the only session it accepts; minder and lane lead), retro and exporter leads |
| `orchestrator` | `fleet assign` (the only caller it accepts), fleet tick (orchestrator action target), retro and exporter leads |
| `planner` | Fleet tick (planner of every project), retro and exporter leads |
| `scope` | Retro (progress projects), fleet saturation, fleet tick planners, coordinator guard, `program check`, `roadmap`, `orphans`, `chain`, `scope status|plan|hygiene|expand --program` |
| `repos` | Retro (pull requests), fleet pull-request reader (at most 20), coordinator guard, `program check`, `reconcile` |
| `lanes` | Coordinator guard, fleet status and tick, `program lane list` |
| `enforce` | Coordinator guard (block or observe) |
| `feedback_project` | `problem report` (the Linear project it files and links tickets in) |

The projects of a scope are its project references and the projects of its
initiative references.

Each tool names the program:

| Tool | Where |
| --- | --- |
| Coordinator guard | `coordinator check --program P`; `[coordinator]` keeps only `state_path` |
| Fleet status, tick and saturation | `--program P`, else the caller's program |
| `next` | `--program P` (stored scope), or `--team T` |
| Retro | `"program": "P"` in the retro file, or `retro snapshot --program P` |
| Cadence | `"program": "P"` on each job; `cadence due --program P` |
| Team metrics exporter | `"program": "P"` on each scope |

The coordinator guard keeps two revisions of the program. The guard
revision covers the program name, the coordinator and the set of lane
addresses. The membership revision covers `linear_team`, the scope references
and the repositories. Changing either one discards the cached report and
restarts idle runs.

The document's `lanes` list is the only roster. `fleet status`, `fleet
tick` and the coordinator guard evaluate exactly those lanes. A registered lane
outside the list has no row. A listed lane with no relay registration is
`DEAD(not_registered)`.

### Check lanes against the relay

```bash
ix-board program lane list EXAMPLE
```

`program lane list` reads the relay registry. It lists sessions registered in
the program's Herdr workspace that are neither a lane nor a role, and lanes
that have no registration. It always exits zero; a registry that cannot be read
in full is reported in the list.

## roadmap

```bash
ix-board roadmap
ix-board roadmap --program EXAMPLE
```

`roadmap` lists initiatives with their projects. It reads Linear's project and
initiative catalogs and makes no issue requests. Each project row shows its
status and Linear's progress percentage, plus leaf task counts when the local
cache holds an issue snapshot. A shared project is listed once, under its
first initiative, with its other initiatives noted. The report also names
projects without an initiative and initiatives without projects. With `--program`,
it covers only the scoped initiatives and projects, and it reports projects of
the scoped initiatives that the scope does not hold. Without `--program`, it
covers the whole workspace.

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

`done`, `total`, `open` and `canceled` count leaf tasks the way `scope status`
does. `counts_source` and `counts_observed_at` say where they came from and when
those issues were read. `roadmap` never reads issues itself, so run a scope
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
ix-board orphans --program EXAMPLE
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
ix-board chain --program EXAMPLE
```

`chain` follows blockers across teams. With an issue, it expands that issue's
blockers. With `--program` and no issue, it starts from every open ticket in the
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
ix-board reconcile "Project name" --program EXAMPLE --stale-days 14
```

`reconcile` compares a project's tickets with GitHub pull requests and
branches. Pull requests come from structured attachment URLs on the tickets;
`--program` adds the program's repositories to the branch search. The report has five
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
