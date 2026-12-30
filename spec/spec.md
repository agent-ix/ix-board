---
type: master-requirements
name: ix-board
org: agent-ix
component_type: rust-cli-library
implementation_language: rust
tags:
  - linear
  - github
  - deterministic-read-tooling
depends_on: []
relationships: []
security_critical: false
---
# Master Requirements Specification

## Purpose

[FR-075](./functional/FR-075-stored-plan.md) stores a program's plan of changes, batches
and landing groups, and changes it with `plan` commands that make only the moves
the declared lifecycles allow.

[FR-076](./functional/FR-076-landing-groups.md) checks a landing group's guards on the facts its
operations set, and `plan controller` makes the moves a pack declares due.
[FR-081](./functional/FR-081-blast-radius-and-risk.md) records each change's blast radius and
risk level, withholds work whose dependency is open or whose files are in progress, and sizes
the review that `merge-ready` and the gate require to the level the pack declares.
[FR-094](./functional/FR-094-protected-handoff-decision.md) answers a protected runtime
whether the named inputs of one exact operation are met.
[FR-097](./functional/FR-097-deliverables-needs-milestones-targets.md) records what each ticket
delivers and needs, the milestones and the targets,
[FR-098](./functional/FR-098-release-work-by-needs-and-milestones.md) holds and releases work by
them, [FR-099](./functional/FR-099-what-is-left.md) shows what is left before a release, and
[FR-100](./functional/FR-100-forecast-what-is-delivered.md) forecasts when it is there.
[FR-101](./functional/FR-101-compare-plans.md) compares the plan with others that have more capacity
or another order. [FR-102](./functional/FR-102-measured-inputs.md) takes build times and workers from
the log, and [FR-103](./functional/FR-103-correct-forecasts.md) corrects a forecast by the error of
earlier ones.

[FR-071](./functional/FR-071-flow-check.md) reports which changes break a rule
of a declared rule pack, with `flow check`, and replays the pack's recorded
cases with `flow replay`.
[FR-088](./functional/FR-088-factory-event-log.md) keeps one append-only log of
typed events, rebuilds the past from the sources with `factory ingest --since`
and replays it, and [FR-089](./functional/FR-089-factory-model-and-contracts.md)
gives each concept one owner, one shared type and one versioned contract.
[FR-090](./functional/FR-090-factory-read-models.md) derives the timeline,
why-not-moving, merge queue and reports from that log,
[FR-091](./functional/FR-091-forecasts-and-resource-scheduling.md) forecasts
finish ranges under resource limits and scores each issued forecast unchanged, and
[FR-092](./functional/FR-092-stalls-and-interventions.md) finds live stalls and
records each intervention with its baseline and outcome.
[FR-077](./functional/FR-077-flow-report.md) reports the pack's measures,
bottlenecks and owners from the log with `flow report`.

[FR-069](./functional/FR-069-blocks.md) gives a Block of tickets one identity
across tracker labels, the lane scope and pull requests, and audits it with
`scope blocks`. A program's assignment mode
([FR-019](./functional/FR-019-program-scope-check.md)) says whether its lanes
get Blocks, plan chunks or ready-queue tickets.

[FR-068](./functional/FR-068-problem-report.md) lets any lane report a broken
tool, credential or host to the program's feedback project in one call. The
coordination tools check their own boundaries: `fleet tick` runs only for the
program's coordinator ([FR-038](./functional/FR-038-fleet-tick.md)), and any
role reads its own open actions and notes from the ledger
([FR-039](./functional/FR-039-fleet-ledger.md)).

[FR-065](./functional/FR-065-retro-cost-per-pr.md) reports tokens and notional
cost per merged pull request from session transcripts.

[FR-066](./functional/FR-066-review-post.md) records a review or a
disposition round on the ticket in one command, and
[FR-067](./functional/FR-067-review-merge-ready.md) tells a code lead whether
a pull request's review record allows a merge.
[FR-072](./functional/FR-072-merge-gate.md) refuses a merge command that
record does not allow, as a hook that runs before the command.
[FR-096](./functional/FR-096-linear-approval-evidence.md) reads from Linear's own
history which account approved a change by moving its issue.
[FR-073](./functional/FR-073-flow-snapshot-check.md) checks saved metric and trace
snapshots against a rule pack.

[FR-082](./functional/FR-082-review-stats.md) counts review methods, rounds and
findings per ticket from the review records.

[FR-085](./functional/FR-085-logjam-flags.md) lists started tickets idle past a
threshold with their cause, action and owner.

[FR-086](./functional/FR-086-flow-measures.md) splits stage time into working and
waiting, times a batch and sets planned against actual figures side by side.

[FR-087](./functional/FR-087-flow-round.md) produces a recurring improvement round
of a program, stores it, and judges the earlier round's proposals and re-plans.

[FR-095](./functional/FR-095-general-metrics.md) compares a program's general metrics with
how its work went before, flags one that gets worse and tightens its limit.

[FR-093](./functional/FR-093-ix-module.md) ships ix-board as the `ix board` module.

[FR-079](./functional/FR-079-review-schedule.md) reports which scheduled
reviews are due or overdue from the declared review plans and results, and
whether a role's declared obligations are done.

[FR-080](./functional/FR-080-flow-extract-traces.md) writes the nightly trace
extract of a coordinator from its check-in log for `flow snapshot`.

[FR-083](./functional/FR-083-plan-project.md) projects when each batch of a
program's plan starts and finishes, with a critical path and a backtest, read-only.

[FR-064](./functional/FR-064-linear-duty-recovery.md) covers reviews and
merge train handoffs recorded on Linear tickets.

[FR-063](./functional/FR-063-lead-list.md) separates each lead's session
activity from its assigned tickets, responsibility and need for attention.

[FR-062](./functional/FR-062-coordination-evidence.md) covers worker occupancy,
build duties and recent evidence for coordination decisions.

[FR-061](./functional/FR-061-program-approvals.md) covers fixed ticket
approvals, atomic lane replenishment and one-time project starts.

SWM-2 gives team leaders deterministic Linear reads for ready work, project
context, and search through the ix-board CLI and library. SWM-3 adds explicit
project status and priority writes so team leaders can control the run queue.
SWM-4 reports evidence of work outside that queue and work that is active but
not landing. SWM-64 extends drift with priority-goal staffing and crowding
assessments using configured distinct-worker minimums and stale thresholds.
SWM-102 adds program scope validation against live Linear and
GitHub catalogs; SWM-103 adds a live program roadmap with derived project
progress. SWM-104 adds read-only reconciliation between Linear project issue
state and linked GitHub pull requests (FR-021). SWM-112 adds a read-only report
of unprojected issues in a program scope (FR-023). SWM-33 adds inline planner
scope inputs that expand initiatives, projects, and issues into Linear issue
sets and blocker layers. SWM-34 adds scope status, blocker-state, and
ready-queue reporting. SWM-35 adds a scope hygiene report and a comparison
with the last successful report for that scope.

## Scope

### In Scope

- The `next --team <T>`, `project-chunk <project>`, and `search <query>` read
  commands and their corresponding library behavior.
- Ready-queue eligibility, blocker layers, reasons, and ordering.
- Shared incremental Linear reads, summary/detail coverage, and SQLite caching
  with configurable TTL (default five minutes), coordinated refresh, quota
  backoff, and explicitly labeled last-snapshot fallback for ordinary reads.
- Fixture-backed checks for queue layering, readiness, and cache invalidation.
- The warm-cache latency target and team-leader skill handoff.
- `project set-status` for `Started`/`Paused` and `project set-priority` for
  supported Linear project priority values; these are ix-board's only writes.
- Inline planner scope inputs that expand selected Linear initiatives,
  projects, and issues into a deduplicated issue set and blocker layers (FR-011).
- Scope status by project and milestone, blocker-state details, and the ready
  queue restricted to scope issues (FR-012).
- Recently closed scope tickets and linked GitHub pull-request activity inside a
  time window, carried by scope status (FR-045).
- Blocked and stalled ticket counts per project, milestone and no-milestone
  group, and the last activity of each in-progress ticket, carried by scope
  status (FR-070).
- Findings of a declared rule pack for a program's open and recently merged
  changes, and a replay of the pack's recorded cases (FR-071). ix-board observes
  the facts; the pack holds the rules and limits and `fsl` evaluates them.
- A log of the factory's events (FR-088), the model and contracts (FR-089), the
  views derived from it (FR-090), forecasts and their scoring (FR-091), live
  stalls and interventions (FR-092).
- Packaging ix-board as the `ix board` module, one package per platform (FR-093).
- A stored plan per program: changes, batches and landing groups with their order,
  lanes, waits and history, changed by commands along declared moves (FR-075).
- Guards of landing group moves checked on declared facts, and a controller that makes
  the moves a rule pack declares due (FR-076).
- Scope hygiene findings for missing project/milestone assignment, overdue
  milestones, linked GitHub pull request status, stale issues, and duplicate
  title groups, plus a diff from the most recent successful report (FR-013).
- Dependency-ordered handoff chunks from a scope, with per-issue readiness and
  acceptance excerpts (FR-014).
- `agents` reports lifecycle activity verdicts (working, waiting, waiting-stuck,
  prompt, asking, idle, unknown) mapped from the fleet engine class, nullable direct/nested active-worker
  counts and source uncertainty for named herdr workspaces on every machine
  ([FR-018](./functional/FR-018-agent-activity-verdicts.md), SWM-158).
- `orphans` reports unprojected open and completed issues for the teams
  associated with projects in a program scope, with read-only project
  suggestions (FR-023).
- `drift` reports per-lead scope and churn signals from structured Linear,
  GitHub, herdr, and OpenTelemetry records, with configurable thresholds,
  a stable JSON field contract, and one text line per lead. Its time-based
  decisions require complete event enumeration and contemporaneous queue
  evidence; incomplete reads produce unavailable signal results.
- `drift` assesses configured priority goals on every invocation, reporting
  completion/transition age against each goal's configured no-progress
  threshold, distinct active assignees against the minimum, and projects and
  ticket IDs that advanced while a goal was stale.
- Program documents are checked against live Linear and GitHub catalogs, and
  program roadmaps derive project progress from live issue records (FR-019 and
  FR-020).
- `chain` expands cross-team blockers from an issue or all open issues in a
  declared project scope, retaining known paths under partial data and bounding
  cycle and path enumeration (FR-022).
- `reconcile` compares a Linear project's issue state and structured pull
  request attachments with paginated GitHub pull-request and branch records;
  incomplete attachment data suppresses conclusions that require a complete
  attachment inventory (FR-021).
- `retro snapshot`, `retro delta` and `retro backfill` measure a team's flow,
  rework, scope growth and progress toward configured gate tickets, keep the
  records in a schema-versioned append-only store outside every git work tree,
  and compare them with the previous snapshot and a baseline. Unreadable
  metrics are reported unavailable, never zero (FR-024 through FR-028).
- `fleet status`, `assign`, `plan-coverage`, `tick`, `saturation`, `calibrate`, `replay` and the fleet ledger classify every evaluated agent lane through one fleet engine from fused hook, host, git and relay evidence, keep lanes fed, and measure detector accuracy against hook ground truth (FR-034 through FR-044, SWM-208, SWM-252, SWM-255 to SWM-258); `agents` UNKNOWN causes are fixed in FR-018 (SWM-210).

### Out of Scope

- Webhook-based cache refresh; SWM-2 uses polling.
- LLM-based interpretation or actions based on ticket or comment prose.
- Mutating Linear fields other than project status and priority, or mutating
  GitHub data. The retro store (FR-025) is local state outside every repository,
  not Linear or GitHub data.
- Writing Linear or relay data from `fleet tick`, `plan-coverage`, `saturation` and `calibrate`; only `fleet assign` writes (the ix-relay FR-072 ordered assignment list, orchestrator role), and defect tickets are emitted for the caller to file.
- Collecting hook events, host probes and relay receipts: owned by ix-relay (PR #52). The build scheduler that supplies sustainable slots is a separate tool.

- Combining retro metrics into a single health score, and scoring subjective
  qualities such as brief clarity or role discipline; the retro commands report
  structured measures only.
- Reading or writing GitHub Issues as part of planner scope resolution.
- Reading or writing GitHub Issues as part of scope hygiene; GitHub is queried
  only for pull requests linked by structured Linear attachments.
- Compatibility layers, legacy readers, or migration shims, except the explicitly
  retained deprecated nullable `live_subagents` alias in
  [FR-018](./functional/FR-018-agent-activity-verdicts.md).
- Copying or vendoring artifacts from another repository.

## System Overview

### System Description

ix-board is a deterministic Linear/GitHub CLI and library. SWM-2 adds fast,
cached Linear reads for a team leader: a reasoned ready queue, a project summary,
and search across tickets and projects. SWM-3 adds narrow project controls:
`Started` runs a project and `Paused` holds it; project priority participates in
the queue order defined by FR-001. SWM-4 adds a read-only drift report for the
configured leads. SWM-102 and SWM-103 add scope validation and live roadmap
reports. SWM-104 adds read-only project-to-pull-request reconciliation through
FR-021. SWM-33 adds inline scope expansion from structured Linear
records; SWM-34 composes that scope with project and milestone status, blocker
states, and the FR-001 ready queue. The library obtains structured source
records through Linear GraphQL and caches read results locally.

### Intended Users

- Team leaders use the CLI and team-leader skill to inspect team and project work.
- Team planners use inline scope selectors to resolve their planned
  initiatives, projects, issues, and blockers.
- Team leads use `scope status` to inspect progress, blockers, and ready work
  within the selected scope.
- Team planners use inline scope selectors and hygiene reports to inspect
  planned work, correct tracking gaps, and see changes since a prior report.
- Team leads use `scope plan` to hand off an ordered slice of open scope
  issues with their readiness and dependency context.
- Program reviewers use `program check` to validate a declared program boundary
  and `roadmap` to report initiative and project progress from live records;
  `orphans` reports unprojected issues and scoped project suggestions.
- Library consumers rely on the same deterministic read results and queue rules.

## Requirements Architecture

SWM-295 adds [FR-046](./functional/FR-046-dangling-references.md): reads complete
over references to unavailable Linear records and report typed warnings, and
FR-030 keeps new milestones in an incremental detail refresh. SWM-296
adds identifiers, initiative membership and cached leaf counts to the FR-020
roadmap.

SWM-185 adds [FR-032](./functional/FR-032-quota-admission-recovery.md) to
distinguish quota admission states, expire paired server observations, and expose
typed refresh outcomes without changing existing public struct construction.
SWM-1528 revises FR-031 and FR-032: Linear's remaining quota decides admission, the
local allocation is a fallback, and a share is kept for operator calls.

SWM-184 adds [US-010](./usecase/US-010-read-within-linear-quota.md),
[FR-030](./functional/FR-030-incremental-linear-cache.md), and
[FR-031](./functional/FR-031-shared-linear-quota.md). It revises
[FR-004](./functional/FR-004-cache-polling.md) ordinary freshness/fallback while
preserving strict bounded reads, and uses native summaries for
[FR-020](./functional/FR-020-program-roadmap.md) and
[FR-019](./functional/FR-019-program-scope-check.md).

The use case US-001 traces to FR-001 through FR-007 and NFR-001. US-002 traces
to FR-008 and FR-009, which depend on the queue and structured-data boundary.
US-003 traces to FR-010 and FR-011, reusing FR-001/FR-002 blocker semantics.
US-004 traces to FR-010 through FR-012, composing the existing scope expansion
and queue rules into a status result.
US-005 traces to FR-013, which uses the canonical scope from FR-011 and the
structured-source boundary in FR-005.
US-006 traces to FR-010, FR-011, FR-012, and FR-014, composing scope
membership, blocker layers, and readiness into an ordered handoff slice.
US-008 traces to FR-019,
FR-020, and FR-023 for validating a declared program scope, building its live
roadmap, and finding unprojected issues. US-001 also traces to FR-021, which
reconciles a selected project's Linear issues and attachments with GitHub
pull-request and branch evidence.
FR-023 specifies the read-only orphan report over a declared program scope.
US-009 traces to FR-024 through FR-028: FR-024 defines the metric catalog and
snapshot, FR-025 the append-only store outside git, FR-026 the
unavailable-not-zero rule with per-metric query provenance, FR-027 the delta
against the previous snapshot and baseline, and FR-028 the baseline backfill.
They reuse the readers behind FR-018, FR-021, FR-022 and FR-023.
FR-049 defines recurring cadence manifests and their persistent run ledger.
Functional acceptance criteria include fixture checks for each drift signal,
queue rules, and cache behavior; NFR-001 specifies a lightweight warm-cache
fixture benchmark.

SWM-208 adds US-011 and FR-034 through FR-043: FR-034 lane classes and source defects, FR-035 assign, FR-036 plan coverage, FR-037 hook-derived scope and drift inputs (constraining FR-008), FR-038 tick actions, FR-039 ledger, FR-040 calibration, FR-041 saturation, FR-042 replay, FR-043 script replacement. SWM-637 rebuilds FR-034 lane classes on the session's own turn lifecycle and adds FR-053 for the source adapters and their contracts check. SWM-252, SWM-255, SWM-256, SWM-257 and SWM-258 extend FR-035 to FR-039 and FR-041 with the evidence the dev-team orchestrator and minder role specs evaluate (capacity discovery history and measurement-source provenance, tick ladder and undetermined action) and add FR-044 for cycle events and the dialog answer log. FR-018 gains the SWM-210 evidence-completeness rules and FR-033 serves the fleet gauges.

## References

- SWM-2, “ix-board: next, project-chunk and search with cache” (Linear).
- SWM-4, “ix-board drift: out-of-scope and churn alerts” (Linear).
- SWM-64, “Detect priority goal crowding and rebalance planner capacity” (Linear).
- SWM-141, “Specify team-retro metric catalog, snapshot store and ix-board retro CLI contract” (Linear).
- The ix-board README and source repository.
