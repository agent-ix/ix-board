---
type: reference
---
# Retro: snapshot, delta and backfill

`ix-board retro` is a group of three commands that measure whether a team's work is converging on its gate tickets. `retro snapshot` takes a measurement, `retro delta` compares it with the previous one and a baseline, and `retro backfill` builds a baseline from history. The dev-team `team-retro` skill runs these on a schedule and scores the team's roles from the numbers.

## Typical use

```bash
export TEAM_RETRO_HOME=~/.local/state/team-retro     # default; project repositories are refused
ix-board retro backfill --config retro.json --since 2026-10-31 --until 2026-11-06   # once, for a baseline
ix-board retro snapshot --program QSL                 # generated cadence job, every 30 minutes
ix-board retro snapshot --config retro.json          # custom scope
ix-board retro delta    --config retro.json          # after each snapshot
```

Use the same `--window` for every snapshot and any backfill; records taken with different windows or thresholds compare as `query_changed`. A snapshot measured 15 to 60 seconds against a live workspace; most of the upper end is the 25-second wait on Herdr when a machine is unreachable.

`ix-board retro snapshot` reads Linear, GitHub, Herdr, relay and Prometheus fleet status, and a few local sources, computes a fixed
catalog of metrics for one team, and appends one record to that team's store. It never writes to
Linear, GitHub or any repository.

## Configuration

A JSON file. `program` and `gate_tickets` are required; a missing or invalid file stops the
command and names the file and field. The program comes from the
[program registry](program-review.md#program-registry). Its name in lower case is the store directory. Its
`linear_team` is the Linear team. Its scope projects and `repos` are the progress projects and
repositories. Its `herdr_workspace` is read for utilization. Its coordinator, orchestrator and
planner are the relay addresses read for undelivered messages. A file that still has `team`,
`linear_teams`, `projects`, `repos`, `herdr_teams` or `relay_leads` is refused.

| Field | Meaning |
|---|---|
| `program` | Registered program name. |
| `gate_tickets` | Issue ids whose transitive blockers define the path. |
| `thresholds` | `pr_idle_hours`, `pr_oversize_lines`, `in_progress_stale_hours`. Each is optional with no default; a metric whose threshold is absent is `unavailable: not configured`. |
| `main_check` | `{"repo": "owner/name", "branch": "main"}`; check-runs define main status. |
| `local_paths` | Directories read for prunable worktrees and disk bytes. |
| `slot_process`, `orphan_slot_hours` | Sibling top-level fields: process-name substring of build-slot wrappers, and the age in hours after which an orphaned wrapper counts. `orphan_slots` needs both. |
| `gate_log` | Path to the gate JSONL log (defaults to `$TEAM_RETRO_HOME/<program in lower case>/gate.jsonl`). The dev-team `team-gate` wrapper writes it, one line per gate run and re-pin. |
| `message_stale_minutes` | Age in minutes after which a pending message to a program role counts as undelivered. `messages_undelivered` needs it. |
| `decision_label` | Linear label marking issues that wait on an owner decision. |
| `baseline_taken_at` | UTC time naming the baseline record. |
| `cost` | Usage range and price table of the `cost` family; see [Cost per pull request](#cost-per-pull-request). |

A metric that needs an absent field is `unavailable` with reason `not configured`.

## Store

Records go to `$TEAM_RETRO_HOME/<program in lower case>/snapshots.jsonl`, defaulting to
`~/.local/state/team-retro`. Each line is one record with `schema_version`, `kind`, `taken_at`,
`team`, `window` and a `metrics` map. The command appends with a single write, never rewrites a
line, and refuses a path that resolves (through symbolic links) inside a git work tree or below a
directory containing `.git`. A repository rooted at `HOME` permits untracked files under the resolved XDG state/data directories. These default to `~/.local/state` and `~/.local/share`; absolute `XDG_STATE_HOME` and `XDG_DATA_HOME` values override them. Tracked files and nested project repositories are refused. It also refuses to append to a file that does not end in a newline,
and a reader stops at a line that does not parse or a `schema_version` newer than it understands.

## Metrics

Each metric has `status` (`ok` or `unavailable`), `value` (null when unavailable), `unit`,
`direction`, `source`, `query` and, when unavailable, `reason`. `query` states the counting rule
with the window and thresholds applied. A source that stops before its last page makes the
metrics that depend on it unavailable rather than smaller.

The ids are `path_remaining`, `path_closed`, `intake_new`, `net_closed_minus_new`,
`gates_remaining`, `path_closed_unverified`, `prs_merged_per_hour`, `pr_cycle_median_hours`,
`pr_cycle_p90_hours`, `prs_open`, `prs_idle`, `prs_oversize`, `prs_ready_unmerged`,
`fix_rounds_max`, `fix_rounds_total`, `head_force_pushes_max`, `done_reopened`,
`main_red_incidents`, `main_red_minutes`, `post_merge_defect_rate`,
`post_merge_defect_prs`, `post_merge_eligible_prs`, `post_merge_defect_attribution_coverage`,
`issues_without_project`, `issues_without_milestone`,
`in_progress_stale`, `source_count_disagreement`, `agents_working_share`,
`agents_idle_minutes_max`, `worktrees_prunable`, `disk_bytes`, `orphan_slots`, `full_gates_max`,
`repins_total`, `build_lock_wait_minutes`, `messages_undelivered`, `decisions_open` and
`decision_oldest_hours`, `prs_per_ticket_max`, `commits_per_pr_max`,
`review_file_only_commits`, `review_rounds_over_limit`, `non_code_check_reruns`,
`unnamed_wait_minutes_max` and `host_load_per_core_max`. The definitions are in
the FR-024 requirement. Additive metrics remain unavailable until their
complete structured source collectors are present.

Boundaries: a pull request is idle at or beyond `pr_idle_hours`; oversize and orphan age are
strictly above their limits. `fix_rounds_*` count only pull requests that are open or were merged
inside the window, keyed by the marker's `pr=` value; a disposition counts only when its `repo=` and `id=` both match a `reviewer` marker whose `repo=` is in `repos`. `head_force_pushes_max` is the largest number of force-push events on one pull request open or merged in the window; ordinary pushes are not counted and no commit hash is stored. A main-branch incident
is a pass-to-fail transition between consecutive checked commits in the window; commits with
pending or no check-runs are skipped, and minutes run from the first failing commit to the next
passing one, or to the snapshot time. `agents_idle_minutes_max` is the largest time since an
agent's last turn. `net_closed_minus_new` counts path completions minus new issues.

A relay address must be `server:workspace:tab`; anything else, or an address with no registration, makes the metric unavailable. Pending inbox entries are read through the relay library, without dequeuing. The relay URL and prefix come from the standard ix-relay settings (`IX_RELAY_URL`, `IX_RELAY_PREFIX`, then `~/.ix/relay/config.toml`). Lane wait activity comes from the fleet engine, the same classifier as `fleet status`.

Speed: the Linear workspace comes from the shared read cache (five-minute TTL) only when a fresh read of the recently updated issues proves it current, otherwise it is refetched; issue histories
are read only for issues updated inside the window and concurrently, reviewer markers are read
per pull request, and the herdr read runs alongside the others with a 25-second limit, after
which the agent metrics are `unavailable`.

### Track post-merge defects

File a Linear issue in the program's team when a defect is discovered after
merge. Apply the `defect` label. Once triage identifies the PR that introduced
the defect, add its GitHub URL as a Linear link attachment titled exactly
`Introduced by`. Use a regular attachment for the fix PR. Canceled and
duplicate issues are excluded.

The scheduled retro snapshot records the rate. Read the latest observation
and its trend with `ix-board retro delta --program QSL`, replacing `QSL` with
your program. For an on-demand capture, use
`ix-board retro snapshot --program QSL --window 7d`. The window selects PRs
whose 14-day follow-up ended during those seven days. A defect counts if it was
filed after the introducing PR merged and within its follow-up. Several defects
from one PR count as one affected PR.

| Metric | What it measures |
| --- | --- |
| `post_merge_defect_rate` | Percentage of eligible merged PRs with at least one confirmed defect. |
| `post_merge_defect_prs` | Eligible PRs with a confirmed attribution. This count is a lower bound while attribution is incomplete. |
| `post_merge_eligible_prs` | Merges in the program's repositories whose follow-up ended in the report window. |
| `post_merge_defect_attribution_coverage` | Percentage of candidate defect issues with exactly one distinct valid introducing PR link. The candidate window runs from just after the earliest eligible merge through the last follow-up end. |

Missing or ambiguous introducing links withhold the rate. A complete read
with eligible merges and no candidate defects gives a zero rate and
unavailable coverage. An empty merge cohort gives an unavailable rate.
Older snapshots and backfill have no post-merge defect measurements.

## Cost per pull request

`retro snapshot` adds a `cost` object to the record: tokens and notional cost per merged pull
request, by role, model and harness, for Claude Code and Codex lanes. It reads the counters
`ix-team-exporter` serves from the session files on each host, through the Prometheus named by
`IX_PROMETHEUS_URL` or `[fleet].prometheus_url`.

### Exporter

Add a `session_cost` object to the exporter configuration:

```json
"session_cost": {
  "state_path": "/var/lib/ix-team-exporter/session-cost.json",
  "claude_projects": "/home/agent/.claude/projects",
  "codex_sessions": "/home/agent/.codex/sessions",
  "max_series": 4000,
  "down_hold_secs": 900,
  "retention_seconds": 2592000
}
```

Only `state_path` is required. The directories default to `$HOME/.claude/projects` and
`$HOME/.codex/sessions`; `session_cost.max_series` (the session series kept) defaults to 4,000
and `down_hold_secs` to 900. It is separate from the top-level `max_series` of a configuration
with scopes, which caps the team series one render serves (default: the larger of 1,000 and 250
per scope); a render above it fails with an error naming `max_series`.
`retention_seconds` defaults to 30 days and must be at least 14 days: a series that has not
grown, and a request id not seen, for that long is dropped. Keep it above the retro `lookback`
plus one day, or the retro reports the family unavailable.

| Series | Labels | Meaning |
|---|---|---|
| `ix_session_tokens_total` | `key`, `ticket`, `role`, `model`, `harness`, `born`, `kind` | Tokens by kind: `input` (fresh), `cache_write`, `cache_read`, `output`. |
| `ix_session_calls_total` | `key`, `ticket`, `role`, `model`, `harness`, `born` | Model calls. |
| `ix_session_dispatches_total` | same | Dispatches whose first call was read. |
| `ix_session_first_call_input_tokens_total` | same | Context tokens of each dispatch's first call. |
| `ix_session_cost_source_up` | `harness` | 0 for `down_hold_secs` after a pass that could not count every call, otherwise 1. |
| `ix_session_cost_counting_since_seconds` | none | Unix second from which usage has been counted. |
| `ix_session_cost_retention_seconds` | none | The collector's `retention_seconds`. |

`key` is the tracker key of the ticket (`SWM` for `SWM-7`), or of the session for usage that
names no ticket, or `unattributed`. The exporter does not choose a program, because several
programs may share a key; the retro selects ticket series by ticket id. `born` is the Unix second
the series began counting: a series dropped after the retention and counted again later is a new
series.

How usage is attributed:

- A Claude request is counted once on the host, in the file that shows it first. A fork repeats
  the calls it inherited and a resumed session repeats earlier requests; neither is counted
  again. A call whose own timestamp is older than `retention_seconds` is never counted, because
  its id may have been dropped.
- A Codex thread counts the increase between its cumulative `token_count` totals. A fork rollout
  is named by its own first `session_meta`; its own items start at the first `agent_message`
  addressed to its agent path. The parent history it copies, including messages other agents
  sent to the parent, is not counted or read for a ticket or role.
- The ticket is the first tracker id in a subagent's dispatch description, otherwise in its
  dispatch text. Tracker ids use the `linear_team` keys of the exporter's programs. A subagent
  naming no ticket keeps the key of its session or parent thread.
- Main-session usage carries no ticket and is reported as overhead.
- The role comes from the first role skill the dispatch names: `/reviewer`, `/coder`,
  `/code-lead`, or a coordinator skill (`/coordinator`, `/program-manager`, `/team-minder`,
  `/fleet-orchestrator`, `/qsl-minder`). A skill also matches as `dev-team:<skill>`. `fix round`
  or `disposition` in the first 300 characters make the role `fix_round` or `disposition`.
  With no role skill, a session addressed `You are <host>:<TEAM>:<lane>` is `lead` (or
  `coordinator` when the lane contains `plan`, `minder` or `coord`), and one whose first line
  starts `COORDINATOR` followed by `:`, `,` or a space is `lead`. A Codex approval guardian is `guardian`. Anything else is
  `unknown`.
- A series that has not grown within `retention_seconds` is appended to
  `<state stem>.records.jsonl` beside `state_path` before it is dropped: its labels, tokens by
  kind, calls and dispatches, so a ticket's tokens by role and model outlive the exporter state.

The collector saves its counters, each file's read position, the request ids it has seen and any
held source event to `state_path`, so a restart neither loses nor recounts lines. A file keeps
its read position while it exists, so a file that changes again after a long idle time is
counted only from where it was left. A file that becomes shorter, or is replaced, is counted from
its new end and holds the source down. The first run reads existing files for their request ids and counts only lines written after it
starts.
A state file of another version is refused; delete it to start again.

### Cost-only exporter

Each host that runs lanes needs a session collector, but only one exporter should read the tracker
and GitHub. On the other hosts, run the exporter in cost-only mode: leave out `scopes` and name
the programs whose `linear_team` keys are the tracker keys.

```json
{
  "version": 1,
  "listen": "127.0.0.1:9464",
  "activity_interval_seconds": 60,
  "programs": ["QSL"],
  "session_cost": {
    "state_path": "/home/agent/.local/state/ix-team-exporter/session-cost.json"
  }
}
```

`programs` lists one or more registered programs, read from the program registry like a scope's
program. A cost-only configuration may set only `version`, `listen`, `activity_interval_seconds`
(the collector's pass interval), `programs` and `session_cost`. A configuration with neither
`scopes` nor `session_cost` is refused, as is one that sets `programs` together with `scopes`.

In cost-only mode the exporter reads the program documents from the relay once, at start, and
nothing else from the relay. It opens no team journal and makes no tracker, GitHub, relay
registration or Herdr request. `/metrics` serves only the `ix_session_*` series above, and
`/healthz` and `/readyz` work as in the full exporter. `listen` on loopback serves only this
host; for a Prometheus on another host, listen on the host's private network address.

On Linux, install the systemd user unit from `deploy/systemd-user/` with the configuration at
`~/.config/ix-team-exporter/config.json` and the binary at `~/.local/bin/ix-team-exporter`:

```bash
mkdir -p ~/.config/ix-team-exporter ~/.config/systemd/user ~/.local/state/ix-team-exporter
cp deploy/systemd-user/ix-team-exporter.service ~/.config/systemd/user/
ix-team-exporter --config ~/.config/ix-team-exporter/config.json --check-config
systemctl --user daemon-reload
systemctl --user enable --now ix-team-exporter.service
loginctl enable-linger "$USER"
```

`--check-config` prints `team metrics configuration valid (cost-only)` for a cost-only
configuration. `loginctl enable-linger` keeps the service running when no session is logged in.
The unit restarts the exporter 30 seconds after a failure.

### Retro configuration

The optional `cost` field sets the usage range and the price table:

```json
"cost": {
  "lookback": "7d",
  "prices": {
    "claude-opus-5-5": {"input": 4, "cache_write": 5, "cache_read": 0.2, "output": 20}
  }
}
```

`lookback` defaults to `7d`. `prices` gives USD per million tokens and replaces the default
table:

| Model | Input | Cache write | Cache read | Output |
|---|---|---|---|---|
| `claude-fable-5-2` | 8 | 10 | 0.20 | 40 |
| `claude-opus-5-5` | 4 | 5 | 0.20 | 20 |
| `claude-sonnet-5-5` | 2 | 2.5 | 0.10 | 10 |

A model with no price reports its tokens with `cost_usd` null and a `cost_reason`.

### Output

`cost.tickets` has one row per ticket whose Linear attachments link a pull request of the
program's repositories merged inside the window. Each row has the merged pull requests, the
tokens and notional cost over `lookback`, and a `breakdown` by role, model and harness with
`calls`, `dispatches`, `first_call_input_mean` and `context_per_call_mean`. Usage is each
counter's value at the end of the range minus its value at the start; a series dropped inside the
range after the retention had not grown. `cost.overhead` has the
usage that names no ticket over the window, by tracker key, with `tokens_per_day`.
`cost.shared_keys` lists the program's tracker keys that another registered program also uses.

```text
cost SWM-7 prs=agent-ix/x#201 tokens=1003610 cost_usd=0.22
cost SWM-10 prs=agent-ix/x#202 tokens=unavailable cost_usd=unavailable (no usage recorded on the hosts that report)
cost overhead key=SWM role=lead model=claude-opus-5-5 harness=claude tokens_per_day=48000 cost_usd=0.32
shared key SWM: programs SWM, TOOLING; its tickets and overhead are not this program's alone
```

A row has `tokens` and `cost_usd` null with a `reason` when the ticket has no usage series, or
when one of its counters went down, stopped being served or has no starting value. The family is
`unavailable` with a `reason` and no rows when the Prometheus URL is not configured or a query
fails, when a harness source was absent or down within the lookback, when an exporter instance that
served within the lookback has no sample at the snapshot, when the lookback plus one day is not
below the served `ix_session_cost_retention_seconds` (or none is served), when a collector started
counting inside the lookback, or when the pull requests or Linear attachments cannot be read
completely.

### Local report

`retro cost-local` measures a period from the session files already on this host, for example
the time before the exporter ran. It reads the Claude and Codex directories directly with the
collector's parsing and attribution, and reads no Prometheus and no collector state. It writes
nothing and does not change any exported counter.

```bash
ix-board retro cost-local --program SWM --since 7d
ix-board retro cost-local --program SWM --since 2026-12-01 --until 2026-12-08 --json
```

`--since` and `--until` take a duration back from now (`7d`), a UTC date or a UTC timestamp;
`--until` defaults to now. `--claude-projects` and `--codex-sessions` replace the `$HOME`
defaults. A call counts when its line time is inside `[since, until)`. Rows have the snapshot's
shape and prices: one per ticket of the program's tracker keys with usage in the window, and one
per ticket with a pull request of the program merged in it, plus overhead by key with
`tokens_per_day`. The first line states that the report covers this host and the given window
only.

```text
coverage: this host only: session files on this machine, calls from 2026-12-07T00:00:00Z up to 2026-12-14T00:00:00Z; other hosts and other windows are not included
program: SWM
source claude /home/me/.claude/projects ok
source codex /home/me/.codex/sessions ok
cost SWM-7 prs=agent-ix/x#201 tokens=1100000 cost_usd=6.00
  role=coder model=claude-opus-5-5 harness=claude tokens=1100000 calls=4 dispatches=1 first_call_input_mean=400000 context_per_call_mean=250000 cost_usd=6.00
cost overhead key=SWM role=lead model=claude-opus-5-5 harness=claude tokens_per_day=285714 cost_usd=8.00
```

When Linear or GitHub cannot be read, the tickets are still listed and the output says
`pull request join unavailable` with the reason. A session directory that cannot be read, a
model call with no readable time, or a program registry that cannot be read makes the report
`unavailable` with no rows.

## Delta

`ix-board retro delta --config retro.json [--json]` (or `--program QSL`) reads only the store; it makes no Linear,
GitHub, Herdr or local request. The latest and previous records are the two `snapshot` records
with the greatest `taken_at`. The baseline is the record whose `taken_at` equals
`baseline_taken_at`, or the earliest record of either kind when that field is absent; a value that
matches no record (compared as the same instant) stops the command with an error naming it, before any no-delta message. Backfilled records serve only as
baseline and history. With fewer than two snapshots the command prints that no delta exists and
exits zero.

For each metric of the latest record it prints the value, the change since the previous snapshot
and the change since the baseline. A change is reported only when both sides are `ok` and their
`query` strings are equal; when either side is `unavailable` the comparison is `unavailable`, and
when the queries differ it is `query_changed` with both queries shown. `regressing` is set for a
metric with direction `up` or `down` when the change moved against the direction in each of the
latest two consecutive comparisons between snapshots (so it needs three snapshots with comparable
queries); `neutral` metrics never regress. There is no combined score.

Delta also emits a `defects` array. Increases in `prs_idle`, `fix_rounds_max` and
`agents_idle_minutes_max` become `retro_metric_rising` defects; an
`unnamed_wait_minutes_max` above 20 becomes `lead_wait_without_named_wait`.
Delta records each finding in the fleet ledger. It sends nothing; read the findings
with `retro delta`. A failed scheduled run shows in `fleet tick` as a `cadence_failed` defect.

The first `ix-board cadence due --program P` creates a default manifest
with one 30-minute retro snapshot job. The job uses `retro snapshot --program P`;
the host scheduler is installed and managed by the operator.

## Backfill

`ix-board retro backfill --config retro.json --since 2026-11-01 [--until 2026-11-06]
[--window 24h] [--json]` appends one `backfill` record per UTC day with `taken_at` at
`23:59:59Z` of that day, measuring window metrics over the half-open window ending at the next UTC
midnight (`[midnight - window, midnight)`), so consecutive 24h days are contiguous to the
millisecond. `--until` defaults to the last complete UTC day; a day that has not ended is refused.

Only these metrics are reconstructed: `prs_merged_per_hour`, `pr_cycle_median_hours` and
`pr_cycle_p90_hours` from pull-request creation and merge timestamps, and `path_closed`,
`intake_new`, `net_closed_minus_new` and `done_reopened` from Linear issue creation and state
history. They use the same functions as `retro snapshot`, fed historical frames. Every other metric
is `unavailable` with reason `not reconstructible`, including `path_remaining`: the blocker graph
at a past time is not recorded. The path is the current set of transitive blockers of the gate
tickets and project membership is each issue's current project, so the four Linear metrics count
today's path and today's project issues as they were on that day. Linear and
GitHub are each read once per run; an incomplete read makes the metrics that depend on it
unavailable for every day.

A day that already has a backfill record is skipped and reported. A range containing the
`taken_at` of any `snapshot` record (from 00:00:00 of the first day up to, not including, 00:00:00
after the last day) is refused, naming that record, and nothing is appended. The
store rules are those of the snapshot. Linear and GitHub only are read; Herdr, the relay and the
local sources are not started.

## Department source files

Department source files are read-only exports of authoritative event history and
classified observations. Configure their paths under `department.parameters`:

```json
{
  "event_logs": [
    {
      "path": "/var/lib/team-retro/build-audit.json",
      "source": "build-audit",
      "kinds": ["movement"]
    }
  ]
}
```

Add a freshness limit for `build-audit` to `department.freshness_seconds`.
Relative paths resolve from the command's working directory. Each capability
has one configured source owner. Missing files, stale observations, denied
reads and incomplete coverage make dependent measurements unavailable.

An export has `version`, `source`, `observed_at`, `coverage` and `events`.
The producer records its actual observation time and confirms complete coverage
through an explicit watermark. This movement export records a complete interval
with no observed movement:

```json
{
  "version": 1,
  "source": "build-audit",
  "observed_at": "2027-01-15T08:00:00Z",
  "coverage": [
    {
      "kind": "movement",
      "entities": ["issue-uuid"],
      "from": "2027-01-14T08:00:00Z",
      "until": "2027-01-15T08:00:00Z",
      "complete": true,
      "movement_sources": ["pr_head", "commit", "worktree"]
    }
  ],
  "events": []
}
```

An empty event list establishes absence only with complete coverage. Movement
coverage must include all three channels from the latest claim through the
snapshot time. Claims, blocked-condition history, completion obligations and
gate histories additionally require `full_history: true`, confirming coverage
from the subject's origin.

Coverage `kind` selects one of `claims`, `movement`, `blocked`, `completion`,
`lanes`, `pin_events`, `checks`, `gates` or `diffs`. Coverage `entities` names
native issue UUIDs for claims/movement/blocked/completion, explicit lane identities
for lanes, dependency identities for pin events, repository identities for checks,
and full `owner/repository#number` identities for gates/diffs.

Each event carries `event_id`, `entity_id`, `event_at`, nullable `sequence`,
`source_ref`, nullable `attribution` and a typed `record`. Equal timestamps require
native sequence evidence. The record kinds and their additional fields are:

- `claim`: a genuine claim or start event.
- `movement`: `channel`, one of `pr_head`, `commit` or `worktree`.
- `blocked`: the observed `blocked` boolean after a condition transition.
- `obligation`: the obligation `name` and its observed `met` boolean.
- `lane`: verified `idle` and structured `ready_issue_ids` assigned to that lane.
- `tag`: the selected native `dependency` and actual tag publication time.
- `repin`: `dependency` and `repository` for an actual committed resolution change.
- `check`: `repository`, nullable full `pr`, and explicit `scope`, either
  `focused` or `workspace`.
- `gate`: full `pr` for a completed aggregate gate invocation.
- `diff`: full `pr` and the classified `repin_only` boolean.

Diff, check and gate records require attribution with `actor`,
`classifier_version`, `offset_start` and `offset_end`. Producers supply these
facts from their own instrumented records or audited exports. Legacy gate logs
provide PR numbers, invocation kinds and timestamps; richer classifications
require an attributed export with explicit identities and coverage.

Set `department.parameters.dependencies` to the native dependencies covered by
pin-event exports. Their coverage must include the configured loop lookback and
the snapshot window plus the tag-to-repin interval. Actual publication events
establish tag time; target commit timestamps alone leave publication unknown.

GitHub collection reads assigned review requests, submitted reviews and explicit
ready-for-review timeline events. Configure `qualifying_review_states` with the
native review states that count, such as `APPROVED` and `CHANGES_REQUESTED`.
Missing readiness events or incomplete pages leave reviewer age unavailable.

The built-in `cargo-revisions-v1` diff classifier compares exact base/head file
contents. It accepts dependency revision selectors and lock resolution changes,
retains workspace package versions as substantive changes, and ignores TOML
formatting. Configure it through `department.parameters.diff_classifier`.

Native tracker history supplies genuine Started entries. Structured attachments
supply exact PR merge joins. Completion obligation records supply their separate
satisfaction evidence. Enrichment retains each field's source age and references;
conflicting classifications remain unavailable.
