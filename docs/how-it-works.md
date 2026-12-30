# How it works

ix-board is a cached reader of structured Linear data. It computes planning
reports from shared summaries and detailed workspace snapshots.

## Structured data only

Filtering, readiness, ordering and every other decision use Linear's structured
fields: workflow states and their types, priorities, manual order, project
status, milestones, initiative membership, parent links and blocker relations.
Ticket descriptions and comments are returned as data. ix-board does not change
its behavior because of their content and does not call a language model. Description
text is used in two places: `search` matches it, and `scope plan` shows
an acceptance-criteria excerpt from it. Neither affects readiness, ordering or
scope membership.

GitHub is read only for pull requests linked by structured Linear attachments
and for the repositories of a program. ix-board does not read or write GitHub
Issues.

## Cache

<a id="cache"></a>

Roadmap and scope checks load native initiative and project summaries. Reports
that need tickets load a separate detailed snapshot. Each dataset defaults to
a five-minute lifetime. A warm read makes no Linear request.

Expired datasets merge records changed since their last successful source read,
with a 60-second overlap. Archived and trashed records observed in a delta leave
active results immediately. A full accessible-catalog scan runs at least daily
when that dataset is requested; it removes unobserved deletions and visibility changes.

One process refreshes at a time using an adjacent operating-system file lock.
Other processes wait up to five seconds and reuse its completed refresh.
Dataset identity includes the exact endpoint, an opaque credential digest, model
version, and coverage. Native Linear credentials bind workspace and authorization
visibility, so changing a credential requires a separate full baseline. Credentials
are never stored in the cache. Quota accounting remains shared across those partitions.
Failed ordinary reads can reuse the last complete compatible snapshot. Such results
carry `stale`, `age_seconds`, `rate_limit_until`, and `failure_reason` in JSON and text.
Bounded library reads preserve their explicit age limit, deadline, and error contract.

Every request reserves shared request and estimated complexity capacity before
send, including histories, update probes, and mutations. Unknown query cost reserves
10,000 complexity units. A response reporting actual complexity replaces its own
reservation exactly once. Missing cost information and unobserved requests keep
their conservative estimates. Response headers supply actual limits and reset times.
Local accounting uses a fixed window and generation, independent of rolling server
reset headers. Late responses cannot refund charges from a newer local window.

Linear's own remaining quota decides admission. A call is admitted when the latest observed
remaining value, plus the refill since then, minus the charges since then, stays at or above
the reserve. Linear's limit is a leaky bucket: it refills all the time, by the full limit in
one window. The window is the reset time of the answer minus the time it was observed. A hold
ends when the refill clears it, not at that reset time. The credit never exceeds the limit.
Every host and tool that spends the same allowance is counted by that number, so no host is
held by a fixed slice of it. A newer response replaces an older observation. Responses to
overlapping requests have no known server order, so the lower one governs until it expires
or is replaced. A reset from another response cannot prolong a hold. A request that never got
an answer stays charged for one window and is then dropped.

The local allocation is a fallback. It limits a dimension only when no live server
observation exists for it: none was recorded, or the last one expired.

Operator calls keep a share of the quota. A command that a person or a coordinator runs by
hand is an operator call: `fleet assign`, `fleet status`, `fleet capacity`, `scope`,
`program`, `lead case-adopt`, `lead recover`, `coordinator check`, `agents`, `factory`, `auth`, the review readbacks and the plan commands other than the controller.
Every other command is a background call, including `plan controller`, `flow`, `review post`,
`review merge-ready`, `cadence` and any command the list does not name. With a 5,000-request
limit and default settings, operator calls stop at 250 remaining (the reserve) and background
calls stop at 750 (the reserve plus an operator share of 500). In the fallback, operator calls
stop at 2,250 used and background calls at 2,025. A timer that runs an operator command can
set `IX_BOARD_REQUEST_CALLER` to its own label, such as `display.scope`, to be counted as a
background call.

A request is recorded with the program and lane of `--program` and `--lane`. A command that runs
without those flags, such as `review merge-ready` in a subagent, can name them in
`IX_BOARD_REQUEST_PROGRAM` and `IX_BOARD_REQUEST_LANE`. The flags win. A value may have up to 160
ASCII letters, digits and `-_.:/`; any other is ignored. They only say who asked: they do not
change the class of a call.

Storage retains up to 131,072 paired observations. A discarded observation causes an
unknown-evidence hold until its owning deadline.
Status summarizes nonblocking evidence by dimension and retains every active blocker.
Server rate limits persist across processes; absent retry metadata means a 60-second cooldown.
No request starts during cooldown, and commands do not sleep or retry.

Run `ix-board cache status --json` to inspect coverage, successful sync and full
reconciliation times, quota state, refresh counters, and admitted GraphQL requests grouped by
command, program, and lane for the preceding hour without credentials or network access. Caller
accounting starts with the upgraded client; earlier aggregate quota records are not attributed
retroactively. The caller list is local cache data and includes only requests admitted at the
shared quota boundary.
Each caller row shows its class, `operator` or `background`.
The text starts with one `gate:` line for operator calls and one for background calls. Each
line says whether the gate is open or held, what decides it, and the numbers behind it.
JSON has the same facts in `admission`.
The labeled `decision` evaluates one operator GraphQL request with a 10,000-unit complexity estimate.
Its `blockers` distinguish the local fallback allocation, the operator share, the locally
enforced server reserve, and actual server cooldown.
Each blocker carries its owning deadline and limiting dimension. `next_reevaluation_at`
is the earliest transition; another blocker can still prevent admission then.
Only an actual server cooldown populates an active `rate_limit_until`.
`latest_refresh` describes the latest recorded attempt. It is null while a refresh
is running or when a bounded timeout left no time to record a final descriptor.
Transport reservations remain counted even when a refresh fails or times out.
Summary and fallback JSON wrap the command payload in `result`, beside freshness metadata.
Fresh detailed commands retain their array or object payload shape. `cache status`
provides every dataset's provenance, and library callers can inspect `cache_freshness()`.
Summary and stale envelopes include `last_successful_sync` and `last_full_reconciliation`.
Library callers can inspect `refresh_outcome()` for cache reuse, refresh success, quota
refusal, source failure, or lock refusal. Native summary callers obtain the same typed
metadata through `summary_snapshot_cached_with_outcome()`. The captured quota decision
belongs to that attempt. Bounded reads retain the decision through this accessor
while preserving their existing typed errors and strict refusal of stale data. Older envelopes with absent outcome metadata read as unknown.

Run `ix-board cache requests --by-run` to see what each run of a command asked: its identity,
the number of requests, how many of them observe, and the number by GraphQL operation. Use
`--last 6h` to look back further, `--program` for one program and `--json` for the same data. A
plan controller run may make eight Linear requests to observe. The report lists it also when it
made none, with the evidence it deferred to a later run.

`IX_BOARD_CACHE_PATH` selects the database path. See [setup](setup.md#cache-location)
for the default locations. `scope hygiene` also stores its most recent baseline
in the same file.

Quota migration installs a transactional writer fence. Older clients fail before
admission with `ix-board quota writer upgrade required; rebuild ix-board clients`.
Rebuild CLI and library consumers before their next source refresh. Existing detail
and summary partitions, successful sync markers, and cached reads remain intact.

Reservations already pending when the fence is installed have unknown late-response
ownership. Status reports their count in `decision.legacy_pending_reservations` and
refuses new sends with `EvidenceUnavailable`. No recovery deadline or actual server
cooldown is inferred. An operator must reconcile those obligations before refresh
can resume; rebuilding alone does not erase them. New-protocol abandoned reservations
keep their usual conservative charge and do not enter this cutover quarantine.

Library callers use `ReadService::workspace_snapshot` for the cached snapshot,
`force_refresh_workspace` to fetch through the cache, and `invalidate_cache`
to discard a snapshot before a write. A forced refresh bypasses the ordinary TTL
and retains the shared quota and refresh coordination.

## Readiness

`next` and the ready queue in `scope status` apply the same rules. A ticket is
ready when all of these hold:

1. Its project status is `Started`. A `Paused` project and its tickets are
   excluded.
2. Its issue state is open. Linear states of type `completed` and `canceled` are
   closed whatever their display names.
3. Its spec state maps to a next step: `Backlog` and `Specify` map to Specify,
   and `Specced` maps to Coding. Tickets in Coding or Review, and tickets in any
   other state, are not offered.
4. Every ticket in its recursive `blocked-by` graph is `Completed`. This
   includes blockers in other teams and other projects. A `Canceled` blocker
   stays unresolved.

A blocker record missing from the snapshot is an error. A dependency cycle is an
error.

### Ordering

Ready tickets are sorted by these keys, in order:

1. Project priority. `No priority` sorts after Urgent, High, Medium and Low.
2. Project manual order.
3. Ticket priority, with the same treatment of `No priority`.
4. Ticket manual order.
5. Project identifier, ticket identifier and ID, as tie-breakers.

Each row's reason states the project, the mapped step and the key values.
Identical snapshots produce identical rows, order and reasons.

## Project chunk

`project-chunk <PROJECT>` returns a project's goal, its milestones, its open
tickets and its blocker layers. A project is found by identifier, UUID or exact
case-insensitive name; an identifier or UUID wins over a colliding name.
Blocker layers are the full transitive `blocked-by` closure of the project's
open tickets, including blockers in other projects and teams and blockers that
are completed or canceled. Prerequisites come before their dependents, and each
layer is sorted by issue identifier.

## Commands that write

Two commands change Linear. Each changes one field of one project.

```bash
ix-board project set-status <PROJECT> <Started|Paused>
ix-board project set-priority <PROJECT> <0|1|2|3|4>
```

Priority `0` is no priority, `1` urgent, `2` high, `3` medium and `4` low. After
a write ix-board updates the cached snapshot with the new value. No
other command writes to Linear or GitHub, and ix-board never writes manual
order.

## Retro store

The `retro` commands append measurement records to a local store outside every git work tree
(`$TEAM_RETRO_HOME`, default `~/.local/state/team-retro`). They write nothing to Linear, GitHub or
any repository. See [retro](retro.md).

## Output and exit status

Text output is for reading in a terminal. `--json` prints one JSON value on
stdout, and diagnostics go to stderr (`--diagnostics-format` and `--color` control
their form). A command exits non-zero when it fails. `issues` also exits
non-zero when every requested issue is missing, `program check` when the scope is
invalid, and `agents` when a machine could not be read.

The public wire types derive JSON Schema. [CLI reference](cli-reference.md#json-schema-export)
shows how to export them.
