---
id: FR-033
title: Export bounded operational-team flow and effort metrics
type: FR
relationships:
  - target: ix://agent-ix/ix-board/FR-029
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-030
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-031
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-066
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-057
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-076
    type: depends_on
---
# FR-033: Export bounded operational-team flow and effort metrics

## Description

When operational scopes are configured, ix-board SHALL export cached flow and
effort measurements using the existing retro calculations and native work
history. Each scope has a stable operational team/scope identity, explicit
Linear selectors and verified lead addresses. The scope names its program in the program
registry ([FR-019](FR-019-program-scope-check.md)), which supplies its Linear team, leads and
Herdr workspace. The exporter SHALL preserve
unavailable evidence and independent assignment, execution and pause facts.
A configuration without scopes runs the exporter in the cost-only mode of
[FR-065](./FR-065-retro-cost-per-pr.md), which exports none of these measurements.

## Behavior

The exporter reads the shared `relay-work-wire` event contract. Transition IDs,
cursors and derived state commit atomically to a versioned SQLite journal.
Current version-3 snapshots establish current bindings without fabricating past starts.
A lead's orchestration is scope effort only when its snapshot lane scope lies in the team scope:
a ticket of the scope population is a member of the lane scope by the FR-055 membership rule
(a ticket reference names it or an ancestor, a project reference is its project, or an initiative
reference holds its project), or a reference is a selected ticket, project or initiative.
The journal has schema version 2; a journal of another version is refused unchanged with a
message naming the file to delete.
The snapshot `paused` object in force at the observation time is the lead's pause.
Stage residence is distinct from sampled lifecycle execution. Scope additions,
removals, decomposition, cancellation and reported completion are separate.
Native ticket/PR links bound PR attribution. Overlapping scope effort is unknown
unless attribution is unique. Selector changes invalidate comparable effort
history. An explicit pause changes intent without erasing observed execution.

HTTP serves cached metrics independently of source reads. Numeric labels are
limited to configured team/scope IDs and bounded stage, state, metric and host
categories. Missing or stale dependent facts omit current numeric values.
Workers share the default coordinated Linear cache and persisted quota gate.
Stale back-off fallback snapshots cannot certify a fresh tracker population;
last-success timestamps retain the actual successful source-sync time.
The exporter surface also serves the bounded fleet gauges defined by [FR-038](./FR-038-fleet-tick.md) and [FR-041](./FR-041-fleet-saturation.md) (`ix_fleet_tick_timestamp_seconds`, `ix_fleet_tick_actions{kind}`, `ix_fleet_ready_buffer_deficit`), omitting a value whose source is unavailable.
A full configuration names at least one scope and any number of them; the
exporter renders at most `max_series` team series (top-level, optional, at least
one); when it is absent the budget is the larger of 1,000 and 250 per scope. A
render that would exceed the budget fails rather than serving part of the series,
with an error naming `max_series`, the series count and the budget. Individual
evidence is retained for at most seven days within a 64 MiB SQLite file limit.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-033-AC-1 | Short stage transitions and removals survive replay; duplicate event IDs do not duplicate durations or cursor advancement, and restart restores the atomic checkpoint. | Test |
| FR-033-AC-2 | Assignment reports alone do not count execution. Consecutive verified unique lifecycle observations count execution; gaps, missing attribution and replacement sessions preserve unknowns. A pause does not remove real observed effort. | Test |
| FR-033-AC-3 | Source outages do not advance assignment accounting beyond the confirmed watermark; a delayed earlier completion remains consumable after recovery. Repeated upserts replace worker identity without resetting a known stage start. | Test |
| FR-033-AC-4 | Size and time retention prune evidence using UTF-8 bytes before exceeding the SQLite ceiling; unsupported schemas and a requested ceiling below allocated pages are refused without rewriting history. | Test |
| FR-033-AC-5 | Missing/stale values and current ages are omitted; source last-success timestamps survive failed attempts; window counts remain gauges and native session/ticket identities never become metric labels. | Test |
| FR-033-AC-6 | Added, removed, canceled, split and completed populations remain separate; changing selectors invalidates old comparable effort points before another ratio is emitted. | Test |
| FR-033-AC-7 | Bootstrap snapshots establish no historical stage start; unreported workers and partial sources remain visible as attribution/data gaps. | Test |
| FR-033-AC-8 | HTTP reads a bounded request line across packet fragments and serves its cached response without querying external sources. | Test |
| FR-033-AC-9 | PR closures distinguish merged and closed-without-merge cohorts; current changes-requested share has a decisive-review denominator, empty denominators are unavailable, and reopen/size measures expose their counting populations. | Test |
| FR-033-AC-10 | Native structured review records deduplicate by comment/artifact identity, latest dispositions distinguish confirmed, rejected and pending findings, malformed or missing evidence remains unavailable, and production regressions are not inferred. | Test |
| FR-033-AC-11 | A read-only local quota frontier gauge counts unexpired observations without creating or changing the quota database or sending API traffic; missing, stale or future observations omit the count and report unavailable monitoring. | Test |
| FR-033-AC-12 | Every exporter GitHub read uses shared persistent admission and response caching. Scheduled collections default to 3,600 seconds independently of tracker/activity polling, never less than 3,600 seconds; a persisted deadline coalesces concurrent workers and survives restart. Tracker-only ticks retain GitHub evidence and its original timestamps within the same selected scope. Diagnostics distinguish explicit server limits, requested backoff, local headroom, permission, transport and validation failures without private response content. A rolling-hour hard ceiling of 40 sends and 1,000 pessimistically reserved GraphQL points survives concurrent workers and restarts. Per-PR REST polling and cache-miss fallbacks are prohibited; historical links use batches of at most 25, with at most 50 older links per repository per collection. Every actual HTTP attempt is admitted once with automatic redirects/retries disabled. Debits and leases use the current admission clock; Retry-After uses the response receipt clock. Server reset/Retry-After cooldowns survive HTTP errors and restart; cooldown or exhausted budget admits zero sends. Unsupported expensive department and commit/check evidence remains explicitly unavailable. | Test |
| FR-033-AC-13 | A complete selected population of at most 50 linked PR identities per repository is read directly in batches of at most 25, with every requested identity present and validated. Larger selections use repository state with at most four 50-row pages per open/recent cohort; incomplete, malformed, absent or stale evidence cannot certify an empty, clean or unmerged population. Required nullable native fields must be present and PR state/timestamps consistent. Cache representations bind the provider and effective credential; unknown credentials cannot reuse private bodies. Cache hits retain source observation times, conditional 304 responses require an existing valid representation, and cached metric values expire after the configured GitHub collection interval plus a 15-minute allowance. Response-cache reuse remains limited to 15 minutes; source age and last-success timestamps remain explicit, and failed refreshes never re-date evidence. Query/output/time and shared SQLite storage limits are enforced: 16 KiB requests, 1 MiB response bodies, 20-second transport deadlines and a 45-second collection admission deadline; response storage is at most one eighth of the journal ceiling capped at 4 MiB and 128 entries, retained at most seven days. | Test |
| FR-033-AC-14 | The exporter serves the fleet tick gauges from the last committed tick in the fleet ledger, omits them when it is older than twice the tick interval, serves the ready-buffer deficit with bounded labels, and omits each value whose source is unavailable. | Test |
| FR-033-AC-15 | The exporter decodes only version-3 work snapshots and refuses an older snapshot with `scope`. A lead's orchestration counts as scope effort only when a reference of its snapshot lane scope is a ticket among the selected tickets or the scope population, or a selected project or initiative; no lane scope, or one outside the team scope, leaves it unattributed. A snapshot `paused` object in force at its observation time marks the lead paused and an absent or ended one marks it not paused. A change of lane scope within one session counts one `scope_revisions` change. | Test |
| FR-033-AC-16 | Each exporter scope names a registered `program`. Its Linear team selector is the program's `linear_team`, its leads are the program's coordinator, orchestrator and planner, and its Herdr workspace is the program's `herdr_workspace` (or the program name); `selectors` may narrow it by initiatives, projects and tickets only. A scope with `leads`, `herdr_teams` or `selectors.team`, an unregistered program, or a program without `linear_team` is refused before the exporter binds or reads a source. | Test |
| FR-033-AC-17 | A version-1 journal (earlier state field names) is refused unchanged with a message naming the journal file and telling the operator to delete it; a new journal is created at version 2. A lane scoped to a project inside a selected initiative is scope effort. | Test |
| FR-033-AC-18 | A configuration with five or more scopes loads with each scope resolved from its program; a configuration with an empty `scopes` list is not a full configuration. | Test |
| FR-033-AC-19 | Without `max_series` the team series budget is the larger of 1,000 and 250 per scope, so ten scopes of about 103 series each render; a render above a configured `max_series` fails with an error naming `max_series`, the series count and the budget, a render at the budget succeeds, and `max_series` of zero is refused. | Test |

## Dependencies

- [FR-029](./FR-029-department-retro-contract.md) owns the shared retro envelope.
- [FR-030](./FR-030-incremental-linear-cache.md) owns coordinated incremental reads and freshness provenance.
- [FR-031](./FR-031-shared-linear-quota.md) owns the shared request budget and cooldown.
- [Relay work history](ix://agent-ix/ix-relay/FR-066) owns transition identities and coverage.
