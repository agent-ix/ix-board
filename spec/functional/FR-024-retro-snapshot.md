---
id: FR-024
title: Snapshot the team convergence metric catalog
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: implements
---
# FR-024: Snapshot the team convergence metric catalog

## Description

`ix-board retro snapshot --config <file> [--window <duration>] [--json]` SHALL
read the structured Linear, GitHub and herdr sources named in the retro
configuration, compute the metric catalog below for the configured team, and
append one record to the store defined by [FR-025](./FR-025-retro-store.md).
`ix-board retro snapshot --program <P>` SHALL need no retro file: it reads the
program from the program registry ([FR-019](./FR-019-program-scope-check.md)) and
auto-detects the gate log under `$TEAM_RETRO_HOME/<p>/gate.jsonl`, where `<p>` is the program
name in lower case.
`--window` takes seconds, minutes, hours or days (`90s`, `20m`, `4h`, `2d`) and
defaults to `24h`. The command SHALL measure window metrics over the trailing window
ending at the snapshot time, and state metrics at the snapshot time. The command SHALL NOT mutate Linear, GitHub or any repository. The
command SHALL NOT derive a value from ticket or comment prose; the only comment
text it reads is the first-line `reviewer` and `reviewer-dispositions` markers
that `/reviewer` posts, parsed as the key=value fields defined below.

### Configuration

The retro configuration is a JSON file with these fields. `program` names a
registered program ([FR-019](./FR-019-program-scope-check.md)). The program
supplies what the file no longer carries: the program name in lower case is the store directory,
so history kept under that name carries over;
its `linear_team` is the Linear team; its `[[projects]]` are the progress projects;
its `[[repos]]` are the team's repositories; its `herdr_workspace` is the Herdr
workspace read for utilization; and its coordinator, orchestrator and planner are
the relay addresses read for undelivered messages. A file that still carries
`team`, `linear_teams`, `projects`, `repos`, `herdr_teams` or `relay_leads` is
refused with an error naming the key and its new place.

| Field | Meaning |
|---|---|
| `program` | Registered program name. |
| `gate_tickets` | Issue ids whose transitive blockers define the path. |
| `thresholds` | `pr_idle_hours`, `pr_oversize_lines`, `in_progress_stale_hours`. Each is optional and has no default; a metric whose threshold is absent is `unavailable` with reason `not configured`. |
| `main_check` | Optional repository and branch; the check-runs of every commit on that branch inside the window define main status. |
| `local_paths` | Optional directories read for prunable worktrees and disk bytes. |
| `slot_process` | Optional process-name substring identifying build-slot wrappers. |
| `orphan_slot_hours` | Optional age in hours after which a wrapper whose parent has exited counts as an orphan. A sibling top-level field of `slot_process`; `orphan_slots` needs both. |
| `gate_log` | Path to the JSONL gate log that the team gate script emits (defaults to `$TEAM_RETRO_HOME/<program in lower case>/gate.jsonl`); lines carry `pr`, `kind` (`gate` or `repin`), `requested_lock_at`, `acquired_lock_at`, `started_at` and `finished_at`. |
| `message_stale_minutes` | Optional age in minutes after which a pending message counts as undelivered. `messages_undelivered` needs it and at least one program role address. |
| `decision_label` | Optional Linear label name marking issues that wait on an owner decision. |
| `review_round_limit` | Optional maximum reviewer round count used by `review_rounds_over_limit`; without it, only that metric is unavailable. |
| `baseline_taken_at` | Optional UTC time naming the baseline record ([FR-027](./FR-027-retro-delta.md)). |

### Metric catalog

The catalog is a fixed list of stable metric ids. Each id SHALL have one
definition, one counting rule, one unit and one good direction (`up`, `down` or
`neutral`), and SHALL be reported only from the source named for it. When a
population is empty, the percentile and ratio metrics SHALL be `unavailable`
with reason `empty population`.

| Family | Metric id | Definition and source |
|---|---|---|
| progress | `path_remaining` | Open issues that transitively block a gate ticket, from the blocker-chain expansion of [FR-022](./FR-022-blocker-chain.md); `unavailable` when that expansion is truncated or partial. |
| progress | `path_closed` | Path issues whose state history shows a move to completed inside the window. Path issues are all transitive blockers of the gate tickets, open or completed. |
| progress | `intake_new` | Issues created inside the window in the configured projects. |
| progress | `net_closed_minus_new` | Path issues that moved to completed inside the window, minus `intake_new`. |
| progress | `tickets_closed_per_hour` | Issues in the configured projects and gate path that moved to completed in the window and have at least one attached merged pull request, counted once, divided by window hours; unavailable when Linear history, issue attachments, or GitHub merge state is incomplete. |
| progress | `gates_remaining` | Gate tickets that are not completed. |
| progress | `path_closed_unverified` | Path issues completed inside the window with no merged pull request attached, per [FR-021](./FR-021-project-reconciliation.md): each pull request URL attached to the issue is checked for a merge on GitHub; `unavailable` when an attachment list was not fully read or GitHub cannot be read. |
| flow | `prs_merged_per_hour` | Pull requests merged inside the window in `repos`, divided by window hours. |
| flow | `pr_cycle_median_hours`, `pr_cycle_p90_hours` | Median and 90th percentile (nearest rank) of creation-to-merge hours for those pull requests. |
| flow | `prs_open`, `prs_idle`, `prs_oversize` | Open pull requests; those with no update for at least `pr_idle_hours`; those whose added plus deleted lines are strictly above `pr_oversize_lines`. |
| flow | `prs_ready_unmerged` | Open non-draft pull requests whose GitHub review decision is `APPROVED`. |
| rework | `fix_rounds_max`, `fix_rounds_total` | For each pull request that is open or was merged inside the window, the highest `round=` among `reviewer-dispositions` markers whose `repo=` and `id=` both match a `reviewer` marker carrying that `pr=` (review ids are allocated per repository, so `id=` alone is not enough); the maximum and the sum over those pull requests. A pull request is keyed by the marker's `pr=` value (`<repo>#<n>`, the repository name without its owner) and only a `reviewer` marker whose `repo=` is named in `repos` and names the pull request's repository counts. Only markers of those pull requests are read. |
| rework | `head_force_pushes_max` | The largest number of force-push events on one pull request that is open or was merged inside the window, from that pull request's timeline. Ordinary pushes are not counted and no commit hash is read into the record. |
| rework | `done_reopened` | Issues of the configured projects and the path whose state history shows a move from completed to a non-completed state inside the window. |
| stability | `main_red_incidents`, `main_red_minutes` | Transitions of the `main_check` branch from passing to failing between consecutive checked commits inside the window, and the total minutes from each incident's first failing commit to the next passing one (to the snapshot time while still failing), from check-run conclusions. A commit with pending or no check-runs is skipped, and a failing run with no earlier passing commit inside the window is not an incident. `unavailable` when `main_check` is absent. |
| stability | `post_merge_defect_rate`, `post_merge_defect_prs`, `post_merge_eligible_prs`, `post_merge_defect_attribution_coverage` | Measure the cohort whose 14-day follow-up ends in the report window. Count each GitHub PR in the program repositories once. A non-canceled, non-duplicate Linear issue from the program team with the `defect` label and one distinct valid GitHub PR attachment titled `Introduced by` attributes a defect to that PR. The issue must have been filed strictly after its merge and by its follow-up end to count. Coverage is the percentage with unambiguous attribution among candidate issues filed after the earliest cohort merge through the last follow-up end, including archived issues. The rate is the percent of eligible PRs with one or more attributed defects. The rate is unavailable when attribution is incomplete. The affected count includes only known attributions. |
| scope | `issues_without_project`, `issues_without_milestone` | Open issues of the program's `linear_team` lacking a project, or lacking a milestone in the structured issue record. |
| scope | `in_progress_stale` | Open started issues of the program's `linear_team` with no state change and no update of an attached pull request inside `in_progress_stale_hours`, where each attached pull request is read from its own repository whatever its state (open, merged or closed); `unavailable` when `in_progress_stale_hours` is absent, when an attachment list was not fully read, or when an attached pull request cannot be read. |
| scope | `source_count_disagreement` | Absolute difference between the open-issue count of the configured projects from the issue snapshot and from the project-chunk read. |
| utilization | `agents_working_share` | Agents whose [FR-018](./FR-018-agent-activity-verdicts.md) verdict is `WORKING` divided by agents reported for the program's `herdr_workspace`. |
| utilization | `agents_idle_minutes_max` | The largest minutes since the last turn ([FR-018](./FR-018-agent-activity-verdicts.md) `last_turn_age_secs`) among those agents that report one. |
| resource | `worktrees_prunable`, `disk_bytes` | Prunable worktrees reported by git, and total bytes, for each directory in `local_paths`. |
| resource | `orphan_slots` | Processes whose command line contains `slot_process`, whose parent has exited and whose age is strictly above `orphan_slot_hours`, from the local process table. |
| rework | `full_gates_max`, `repins_total` | From `gate_log` lines finished inside the window: the largest number of `gate` lines for one `pr`, and the count of `repin` lines. |
| resource | `build_lock_wait_minutes` | Sum of `acquired_lock_at` minus `requested_lock_at` over `gate_log` lines finished inside the window. |
| utilization | `messages_undelivered` | Messages pending longer than `message_stale_minutes` in the ix-relay bus queues of the program's role addresses (coordinator, orchestrator and planner), read without dequeuing. Queues are keyed by the registered session name, so each address is resolved read-only through the bus registry by machine, workspace and tab, and the messages of every matching registration count; an address with no registration makes the metric `unavailable`. The bus URL and prefix come from `IX_RELAY_URL` and `IX_RELAY_PREFIX`, then `~/.ix/relay/config.toml`, then the relay defaults. |
| scope | `decisions_open`, `decision_oldest_hours` | Open issues carrying `decision_label`, and the age in hours of the oldest. |
| rework | `prs_per_ticket_max` | Largest number of pull requests attached to one configured project or gate-path issue, from the complete Linear attachment list and matching GitHub pull requests. |
| rework | `commits_per_pr_max`, `review_file_only_commits` | Largest commit count on an open or merged-in-window pull request, and total commits whose complete changed-file list contains only `reviews/` paths, from complete GitHub commit and file pages. |
| rework | `review_rounds_over_limit` | Number of open or merged-in-window pull requests whose highest matching reviewer-disposition `round=` exceeds `review_round_limit`; unavailable when the limit or marker population is not configured or complete. |
| rework | `non_code_check_reruns` | Check runs repeated after a pull-request head move where every intervening commit changes only documentation, tests, or review records; source is complete GitHub head, commit-file and check-run history. |
| utilization | `unnamed_wait_minutes_max` | Greatest age of a team lane's last relay activity while complete fleet status classifies it `LOOP(wait_loop)`; a `wait_loop` classification carries no structured wait name. Unavailable when relay or fleet status evidence is incomplete. |
| resource | `host_load_per_core_max` | Maximum one-minute host load divided by logical core count for configured build hosts, from complete scheduler host observations. |

The command reads the state history of an issue only when the issue was updated inside the window (or, for `in_progress_stale`, inside `in_progress_stale_hours`), because an issue cannot change state without being updated. That holds only for a current update time, so the issue snapshot must be proven current first: a cached snapshot is used only when a fresh read of the issues updated since then shows the same update time for each, and is refetched otherwise. Independent histories are read concurrently, and a partial read is never reported as a smaller count.

A later catalog version adds ids only; it SHALL NOT change the definition of an
existing id (see [FR-025](./FR-025-retro-store.md)).

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-024-AC-1 | Given fixture Linear, GitHub and herdr records, the command appends exactly one record containing every catalog id, with the fixture's expected value or unavailable status for each. | Test |
| FR-024-AC-2 | `path_remaining` equals the open transitive blockers of the gate tickets and excludes issues that block no gate; it is `unavailable` when the blocker expansion is truncated. `path_closed` counts only completions inside the window. | Test |
| FR-024-AC-3 | `net_closed_minus_new` subtracts `intake_new` from path issues completed inside the window, counts each completed path issue once, and `intake_new` counts only issues created inside the window. | Test |
| FR-024-AC-4 | `prs_merged_per_hour` equals merged count divided by window hours, and `pr_cycle_median_hours` and `pr_cycle_p90_hours` match the nearest-rank values for a fixture with an even count and an outlier. | Test |
| FR-024-AC-5 | `prs_open`, `prs_idle`, `prs_oversize` and `prs_ready_unmerged` match the fixture for pull requests that straddle each threshold, a draft, and an approved and an unapproved pull request. | Test |
| FR-024-AC-6 | `fix_rounds_max` and `fix_rounds_total` count only pull requests that are open or were merged inside the window, and are computed from marker first lines only: a comment containing the marker text in its body but not on its first line, and a human comment, change neither value; a disposition marker whose `repo=` and `id=` match no `reviewer` marker of a counted pull request is ignored. | Test |
| FR-024-AC-7 | `head_force_pushes_max` (force-push events only, so a pull request pushed once counts zero), `done_reopened` and `main_red_incidents` match the fixture's timeline, state history and check-runs; `main_red_incidents` is `unavailable` with reason `not configured` when `main_check` is absent. | Test |
| FR-024-AC-8 | `issues_without_project`, `issues_without_milestone`, `in_progress_stale` and `source_count_disagreement` match the fixture, and a stale issue with a recently updated attached pull request is not counted, including one in another repository or closed without merging; an unreadable attached pull request makes the metric unavailable. | Test |
| FR-024-AC-9 | `agents_working_share` and `agents_idle_minutes_max` match the fixture rows, and an empty agent list yields `unavailable` with reason `empty population`. | Test |
| FR-024-AC-10 | `worktrees_prunable` and `disk_bytes` match a fixture directory with a prunable worktree, and are `unavailable` with reason `not configured` when `local_paths` is absent. | Test |
| FR-024-AC-11 | `full_gates_max`, `repins_total`, `build_lock_wait_minutes`, `orphan_slots`, `messages_undelivered`, `decisions_open` and `decision_oldest_hours` match the fixture gate log, process table, relay queue and labeled issues, and each is `unavailable` with reason `not configured` when its configuration field is absent; a relay address resolves to the queues of its matching registrations, and an address that is not `server:workspace:tab`, or has no registration, makes `messages_undelivered` `unavailable`. | Test |
| FR-024-AC-15 | `main_red_incidents` and `main_red_minutes` count a fail-then-pass sequence across three commits inside the window as one incident with the minutes between the failing and the next passing commit, and count a still-failing branch to the snapshot time. | Test |
| FR-024-AC-16 | `gates_remaining` counts gate tickets not completed, and `path_closed_unverified` counts a path issue completed inside the window with no merged pull request attached and not one with a merged pull request. | Test |
| FR-024-AC-17 | A configuration file that is missing, unreadable, not valid JSON, or lacks `program` or `gate_tickets` stops the command with a non-zero exit and a message naming the file and the field, and appends nothing. | Test |
| FR-024-AC-18 | A missing threshold makes only the metrics that use it `unavailable` with reason `not configured`, and `slot_process` without `orphan_slot_hours`, and the reverse, or `message_stale_minutes` without any program role address, or a role address without `message_stale_minutes`, makes its metric `unavailable` with reason `not configured`. | Test |
| FR-024-AC-19 | `tickets_closed_per_hour` counts the unique configured project/path issues completed inside the half-open event window that have an attached merged pull request, divides by window hours, and is unavailable when state history, issue attachments or GitHub merge state is incomplete. | Test |
| FR-024-AC-20 | The additive churn metric IDs are present in each snapshot; until their complete structured collectors are configured, they are unavailable with no invented values. The role evaluator passes hand-written stored values through the corresponding `retro.<metric_id>` adapters. | Test |
| FR-024-AC-21 | `unnamed_wait_minutes_max` is catalogued as a utilization metric measured in minutes with a lower-is-better direction. | Test |
| FR-024-AC-22 | `host_load_per_core_max` is present in the catalog and is unavailable without a complete host collector; no value is invented. | Test |
| FR-024-AC-12 | The command makes no Linear mutation, no GitHub write and no repository write; test source doubles that record writes see none. | Test |
| FR-024-AC-13 | Each source is read with one paginated pass per run, and a source read that does not reach its last page makes dependent metrics unavailable ([FR-026](./FR-026-retro-unavailable-not-zero.md)). | Test |
| FR-024-AC-14 | `--json` output exposes every metric with id, value, unit, direction, status, source, query and its FR-024 catalog family as `class`; it includes the FR-029 department class as `department_class` when defined. These class fields are output-only and are never written to the append-only store. Text output prints one line per metric. | Test |
| FR-024-AC-23 | `ix-board::retro::decode_saved_report` accepts the record payload of `retro snapshot --json` containing these class fields; older pinned readers that reject unknown metric fields reject this output. This acceptance covers the record payload only, excluding stale-cache freshness keys added by the CLI wrapper. | Test |
| FR-024-AC-24 | `retro snapshot --program P` uses the program's Herdr workspace, discovers `$TEAM_RETRO_HOME/p/gate.jsonl` (`p` is the lower-case program name), and unavailable metrics name the missing Herdr or gate_log source. | Test |
| FR-024-AC-25 | `unnamed_wait_minutes_max` reports the greatest age of last relay activity for team lanes classified `LOOP(wait_loop)` by fleet status, and is unavailable, naming the lanes, when relay evidence is incomplete or any team lane's row is not `evidence_complete`. Evidence gaps on lanes outside the team do not make it unavailable. | Test |
| FR-024-AC-26 | A retro file names `program` and `gate_tickets` (both required). The resolved configuration takes its store name from the lower-case program name, its Linear team from `linear_team`, its projects and repositories from `[[projects]]` and `[[repos]]`, its Herdr workspace from `herdr_workspace` (or the program name) and its relay leads from the role addresses. A file naming an unregistered program, a program without `linear_team`, or another program than the one resolved, is refused; a file with `team`, `linear_teams`, `projects`, `repos`, `herdr_teams` or `relay_leads` is refused with an error naming the file, the key and its new place. `retro snapshot` and `retro delta` take `--program P` in place of `--team`. | Test |
| FR-024-AC-27 | `retro snapshot --timeout <secs>` bounds the whole run: collection runs in a supervised child process that is stopped at the deadline. A run stopped at the deadline commits nothing, names the sources that did not finish and exits non-zero. | Test |
| FR-024-AC-28 | The post-merge defect metrics count distinct PRs in the matured cohort and use explicit introducing attachments and issue creation times. Missing or conflicting links reduce coverage and make the rate unavailable. An empty eligible population or an incomplete source cannot produce a rate. A complete read with eligible PRs and no candidate defects produces a zero rate and unavailable coverage. | Test |

## Dependencies

- **Upstream**: [US-009](../usecase/US-009-review-work-convergence.md); [FR-005](./FR-005-structured-data-boundary.md); the readers behind [FR-018](./FR-018-agent-activity-verdicts.md), [FR-021](./FR-021-project-reconciliation.md), [FR-022](./FR-022-blocker-chain.md) and [FR-023](./FR-023-unprojected-issues.md); the issue-history reader that drift uses ([FR-008](./FR-008-drift-signals.md)). New readers this feature adds are limited to Linear comment markers, pull-request size, issue milestones and labels, pull-request timeline, check-runs, the gate log, the ix-relay queue and local git, disk and process reads. Linear ticket SWM-132 collects attributed history for the dashboard; the retro commands reuse its reader once it lands and do not duplicate it.
- **Downstream**: [FR-025](./FR-025-retro-store.md), [FR-026](./FR-026-retro-unavailable-not-zero.md), [FR-027](./FR-027-retro-delta.md), [FR-028](./FR-028-retro-backfill.md).
