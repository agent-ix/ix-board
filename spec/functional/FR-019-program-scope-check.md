---
id: FR-019
title: Check a program scope against live catalogs
type: FR
provenance:
  source: SWM-102
---
# FR-019: Check a program scope against live catalogs

## Description

The `scope check` command SHALL validate a TOML program scope file against
structured Linear initiative and project catalogs and GitHub repository
availability. It SHALL report missing initiatives, missing projects, missing
repositories, and projects that are not placed in the declared scope. It SHALL
make no changes to Linear or GitHub.

The command SHALL reuse the shared initiative/project summary catalogs without
enumerating issues or histories; it SHALL expose Linear source freshness even
when a quota cooldown requires the last complete catalog.

The scope file SHALL describe program membership and ownership only. It SHALL
not persist counts or other values that can be derived from live source data.
GitHub repository probes SHALL have a bounded request timeout and report a
timeout as an error naming the affected repository.

### Program registry

The scope file SHALL be the one definition of a program. `[programs.<P>]` in the
ix-board configuration SHALL be the program registry: each entry names the
absolute path of the program's scope file (`scope`) and the coordinator guard's
`enforce` flag, and nothing else. Besides projects, repositories and lanes, the
scope file MAY name the program's `linear_team`, `herdr_workspace` (the program
name when absent), `coordinator`, `orchestrator`, `planner` and `plan`, and a
per-lane `slots` count.

The retro configuration, the fleet (`[fleet]` and `[fleet_tick]`), the team
metrics exporter, cadence and the coordinator guard SHALL take a program name
and read the program's projects, repositories, lanes, Linear team and roles
from the registry and the scope file. Each keeps only its own settings. Each tool
SHALL refuse a configuration that still carries a key the registry replaced,
with an error that names the key and the place that replaced it. There is no
fallback to the removed keys.

`scope lanes --program P` SHALL compare the program's `[[lanes]]` with the relay
registry and report two lists: sessions registered in the program's Herdr
workspace that are neither a listed lane nor a role, and listed lanes with no
registration.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-019-AC-1 | The scope loader accepts the documented TOML program, initiative, project placement, repository, lane, and out-of-scope fields; rejects unknown fields and invalid or duplicate placements; and does not accept stored tallies. | Test |
| FR-019-AC-2 | Given the scope and live Linear catalogs, the check reports missing initiatives, missing projects, and unplaced projects; given GitHub results, it reports missing repositories and treats an unauthenticated 404 as unverifiable rather than asserting absence. | Test |
| FR-019-AC-3 | Every GitHub repository request has a finite timeout; a timed-out request returns an error identifying the repository and does not produce a successful check report. | Test |
| FR-019-AC-4 | Scope checking is read-only with respect to Linear and GitHub. | Inspection |
| FR-019-AC-5 | Cold and warm scope checks fetch no issue/history pages, reuse summary catalogs, and expose stale/age/cooldown metadata when using a last complete catalog. | Test |
| FR-019-AC-6 | The scope loader accepts optional `linear_team`, `herdr_workspace`, `coordinator`, `orchestrator`, `planner`, `plan` and per-lane `slots`. It refuses an empty `linear_team`, `herdr_workspace` or `plan`, a role that is not a `server:workspace:tab` address, a role that is also a listed lane, a lane listed twice ignoring case, zero `slots`, and any unknown field. `scope check` reports `plan` in its text and JSON output, and `plan` does not affect validity. | Test |
| FR-019-AC-7 | A program name resolves, ignoring case, to exactly one `[programs.<P>]` entry with an absolute `scope` path and optional boolean `enforce`; the scope file must name the same program. The resolved program gives its Linear team, projects, repositories, lane addresses, Herdr workspace and the distinct role addresses (coordinator, orchestrator, planner). A missing entry, a relative path, a scope naming another program, or a tool needing an unset `linear_team` or `coordinator` is refused with an error naming the program, the field and the tool. | Test |
| FR-019-AC-8 | Every configuration key the registry replaced is refused with an error naming the key and its new place: `[coordinator.programs]` and an entry `coordinator`; `[fleet]` `team_keys`, `saturation_projects` and `github_repositories`; `[fleet_tick]` `orchestrator`, `minder`, `leads` and `planners`; retro `team`, `linear_teams`, `projects`, `repos`, `herdr_teams` and `relay_leads`; exporter scope `leads`, `herdr_teams` and `selectors.team`; and cadence job `team`. | Test |
| FR-019-AC-9 | `scope lanes --program P` lists the registered addresses in the program's Herdr workspace that are neither a listed lane nor a role, and the listed lanes with no registration, comparing addresses ignoring case. It exits zero only when both lists are empty, and reports an error, not a drift report, when the relay registry cannot be read completely. `scope check` accepts `--program P` in place of `--scope FILE`. | Test |

## Dependencies

- Structured Linear initiative and project catalog reads.
- GitHub repository API reads.
- The ix-relay registration registry, for `scope lanes`.
