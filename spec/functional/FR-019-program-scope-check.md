---
id: FR-019
title: Check a program scope against live catalogs
type: FR
provenance:
  source: SWM-102
---
# FR-019: Check a program scope against live catalogs

## Description

The `program check` command SHALL validate a program document against
structured Linear initiative and project catalogs and GitHub repository
availability. It SHALL report the initiative and project references of the
program scope ([FR-055](./FR-055-one-scope.md)) that name no live record, and
missing repositories. It SHALL
make no changes to Linear or GitHub.

The command SHALL reuse the shared initiative/project summary catalogs without
enumerating issues or histories; it SHALL expose Linear source freshness even
when a quota cooldown requires the last complete catalog.

The program document SHALL describe program membership and ownership only. It SHALL
not persist counts or other values that can be derived from live source data.
GitHub repository probes SHALL have a bounded request timeout and report a
timeout as an error naming the affected repository.

### Program registry

The program document in the relay ([FR-055](./FR-055-one-scope.md), ix-relay FR-077)
SHALL be the one definition of a program; the relay's program documents are the program
registry, shared by every host. The ix-board configuration SHALL NOT register programs: a
`[programs.<P>]` table is refused. The document SHALL carry `"version": 1` and the
coordinator guard's `enforce` flag (false when absent). Besides its `scope`, repositories
and lanes, the document MAY name the program's `linear_team`, `herdr_workspace` (the program
name when absent), `coordinator`, `orchestrator` and `planner`, and a
per-lane `slots` count.

The retro configuration, the fleet (`[fleet]` and `[fleet_tick]`), the team
metrics exporter, cadence and the coordinator guard SHALL take a program name
and read the program's projects, repositories, lanes, Linear team and roles
from the program document. Each keeps only its own settings. Each tool
SHALL refuse a configuration that still carries a key the registry replaced,
with an error that names the key and the place that replaced it. There is no
fallback to the removed keys.

`program lane list P` SHALL compare the program's `[[lanes]]` with the relay
registry and report each listed lane's registration and the sessions registered in
the program's Herdr workspace that are neither a listed lane nor a role.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-019-AC-1 | The scope loader accepts the documented version-2 TOML program, `[scope]`, repository and lane fields; rejects unknown fields (including the removed `[[initiatives]]`, `[[projects]]`, `out_of_scope` and lane `owns`); and does not accept stored tallies. | Test |
| FR-019-AC-2 | Given the scope and live Linear catalogs, the check reports initiative and project references that name no live record; given GitHub results, it reports missing repositories and treats an unauthenticated 404 as unverifiable rather than asserting absence. | Test |
| FR-019-AC-3 | Every GitHub repository request has a finite timeout; a timed-out request returns an error identifying the repository and does not produce a successful check report. | Test |
| FR-019-AC-4 | Scope checking is read-only with respect to Linear and GitHub. | Inspection |
| FR-019-AC-5 | Cold and warm scope checks fetch no issue/history pages, reuse summary catalogs, and expose stale/age/cooldown metadata when using a last complete catalog. | Test |
| FR-019-AC-6 | The scope loader accepts optional `linear_team`, `herdr_workspace`, `coordinator`, `orchestrator`, `planner` and per-lane `slots`. It refuses an empty `linear_team` or `herdr_workspace`, a role that is not a `server:workspace:tab` address, a role that is also a listed lane, a lane listed twice ignoring case, zero `slots`, and any unknown field, `plan` included. | Test |
| FR-019-AC-7 | A program name resolves, compared exactly with case, to the one program document in the relay with an optional boolean `enforce`; the document must name the same program. The resolved program gives its Linear team, projects, repositories, lane addresses, Herdr workspace and the distinct role addresses (coordinator, orchestrator, planner). A missing document (naming a program that differs only in case), a document naming another program, or a tool needing an unset `linear_team` or `coordinator` is refused with an error naming the program, the field and the tool. | Test |
| FR-019-AC-8 | Every configuration key the registry replaced is refused with an error naming the key and its new place: `[coordinator.programs]` and an entry `coordinator`; `[fleet]` `team_keys`, `saturation_projects` and `github_repositories`; `[fleet_tick]` `orchestrator`, `minder`, `leads` and `planners`; retro `team`, `linear_teams`, `projects`, `repos`, `herdr_teams` and `relay_leads`; exporter scope `leads`, `herdr_teams` and `selectors.team`; and cadence job `team`. | Test |
| FR-019-AC-9 | `program lane list P` lists each roster lane with its slots and whether it is registered, and the registered addresses in the program's Herdr workspace that are neither a listed lane nor a role, comparing addresses ignoring case. It exits zero, and an incomplete or unreadable relay registry leaves `registered` unknown and names the reason. `program check` takes a program name and no file. | Test |
| FR-019-AC-10 | The program document carries an optional assignment mode: `blocks`, `chunks` or `ready_queue`. `ready_queue` is the default and is never serialized, even when set explicitly, so a document set to `ready_queue` is byte-identical to one without the key; `blocks` and `chunks` are serialized as `assignment`. | Test |

## Dependencies

- Structured Linear initiative and project catalog reads.
- GitHub repository API reads.
- The ix-relay registration registry, for `program lane list`.
