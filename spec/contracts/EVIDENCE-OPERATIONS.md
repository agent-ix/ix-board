---
id: EVIDENCE-OPERATIONS
title: "Evidence operation and clock registry"
type: value_object
object: value_object
---
# Evidence operation and clock registry

Normative local operation groups for M50/M51/M52/M53/M54 and Board measurement/schedule consumers. Sources: T1 §§3,5,7.2, T3 §8.1 and machine drafts §§5.7–5.9 at 30 December 2026. This registry supplies design ceilings, not claims of live measured cost. It creates no installed executable or enabled provider operation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| command_variant | String | 1..1 | |
| source | String | 1..1 | |
| operation_group | String | 1..1 | |
| absolute_deadline_seconds | Integer | 1..1 | min: 1 |
| page_ceiling | Integer | 1..1 | min: 0 |
| evidence_requirement | String | 1..1 | |
| policy_revision | String | 1..1 | |

## Admission interpretation

A command declaration binds an exact parsed variant/alias, source operation group, provider scope, purpose, minimum cost and all applicable ceilings before a RunContext is created. A formula is evaluated from the verified changed-set cardinalities defined below; unknown cardinality never becomes zero and defers affected work. All pages, retries, conditional 304s and child data queries consume reservations. One deadline covers all pages/repositories/client objects; cache hits spend no provider permit.

FreshComplete is mandatory for authoritative enumeration/absence, mutation authorization, ownership, acceptance, merge and closure. FreshPositive may establish the particular observed record only. DisplayWithin requires an explicit permitted age and carries original collected_at and coverage; no unspecified stale age is accepted. Controller workspace remains cache-only. Historical analysis may use dated complete intervals and excludes gap-overlapping durations. Raw gh pagination/data subprocess bypass is removed. Relay missing/unreadable/unavailable and Prometheus per-expression failure stay distinct per key.

## Sourced clocks and ceilings

| Value | Owner | Binding | Unknown result |
|---|---|---|---|
| coordinator check 30 s total | Board RunContext | All child collection, supervision and publication | Do not start run |
| plan controller/flow check 30 s total | Board RunContext | All source work and completion | Do not start run |
| fleet tick 45 s, final 5 s commit reserve | Board RunContext | No new collection during reserve | Defer new source work |
| Linear request 30 s shortened by remaining run time | LinearSource adapter | E228 deadline | Never restart command deadline |
| GitHub flow/controller 15 s source budget | GitHubSource | Inside 30 s run ceiling | Affected repository deferred |
| GitHub protected lookup 15 s; review evidence 30 s where configured | GitHubSource | Shortened by effect authorization expiry | Effect remains held |
| lead evidence 3 s provider budget, 60 s evidence age | Lead source adapter | Per exact ticket/PR | Suppress dependent duty |
| workspace TTL 300 s; Linear delta overlap 60 s | M51/M54 | Exact namespace/projection | Complete earlier payload stays dated |
| Relay flow timeout 10 s; registry default 10 s | RelaySource | Shortened by RunContext | Typed unavailable per key |
| host/Fleet observation normally 20 s | Host source adapter | Shortened by overall run | Gap per host/fact |
| Prometheus instant 15 s; range 10 s | Metrics source adapter | Per distinct expression/window/time | Gap per expression |
| Board wake every 30 min; triage every 2 h | M57/M68 | Missed policy awaits D110 | No duty instantiation using a guessed policy |
| morning 07:00 and evening 17:00 fixed -08:00, 30 min window | M68 | Fixed-offset declaration | No implicit DST adjustment |
| improvement round every 7 days | M68 | Receipt plus proposals/decision references | Overdue remains visible |
| quota reserves/horizon, shared credential reservation | OWNER D082/D083 | Proposed 250/500/60 s are not defaults | Hold/defer affected admission |
| measurement series freshness | OWNER/series owner D102 | Positive explicit series policy | Not current; registration blocked |
| improvement minimum coverage/window | OWNER/measure owner D105 | Positive explicit policy | No application/scoring verdict |
| job execution/start/deadline, refresh claim expiry/wait, gap age, replay batch bound | Declared Board job/adapter owner | Required declaration, no sourced global value | Refuse activation/claim; never arm guessed timer |

## Operation groups, consumers and cost contracts

The following source inventory preserves exact existing family names and their consumer/cost formulas. It is adopted as the design group registry, with the evidence requirements and run ceilings above. Each family call must enter its named port; a family whose provider operation or aliases are absent must refuse until a concrete declaration is added. This known implementation elaboration gap does not permit unrestricted external calls.

### 3. Current external-call inventory

Paths below are relative to `src/`. The inventory groups callers sharing the same transport operation. Local Git inspection, parsing, ledger queries and fixture-only transports do not incur third-party API requests.

### Cost notation

- `p(n,k) = max(1, ceil(n/k))` for a connection that must be queried, including an empty connection.
- `b(n,k) = ceil(n/k)` for a batch of already-known keys. An empty batch makes no request.
- `R` repositories, `P` PRs, `B` branches, `T` tickets, `L` lanes, `H` hosts.
- `Cᵢ` comments on ticket `i`, `Mᵢ` matching structured comments, `Aᵢ` attachments, `Eᵢ` history events.
- `W` is the workspace refresh cost below. `S` is the summary refresh cost.
- A page is one HTTP request. A conditional request returning 304 still costs one request.
- Relay counts are client operations or pipeline round trips. Server-side commands inside Relay library methods require separate transport instrumentation.
- **Keep** means the operation has the right purpose and granularity. **Narrow** means preserve its purpose with less work or a smaller failure domain. **Remove** means eliminate the operation.

### 3.1 Linear GraphQL

The common transport is `linear.rs::request_within`, reached through `request`, `query_within`, `GraphQl::call` and `BoundedLinear`. It uses a 30-second request timeout, shortened by an applicable deadline. It disables transparent retries and redirects, reserves quota before sending and observes response evidence. Unless stated otherwise there is no separate aggregate command deadline at this level.

| File and function | Commands and cost today | Cache, deadline, failure | Decision |
|---|---|---|---|
| `linear.rs::fetch_workspace_delta`, `complete_relations`, `complete_attachments`, `lib.rs::ReadService` | `next`, `search`, `issues`, `project-chunk`, `scope report`, `chain`, `orphans`, `failures`, `logjam`, `reconcile`, `drift`, `hygiene`, `agents`, Fleet, coordinator, flow, plan, factory, retro and automation. `W = p(projects,20) + p(issues,50) + relation overflow pages + attachment overflow pages + applicable initiative delta`. | SQLite detail snapshot, ordinary TTL 300 s. Delta uses a 60 s overlap. Relation connections begin with 10 and continue at 50. Attachments use bounded pages of 250. Some nested truncations reject the refresh. `ReadService` can retain a stale copy. | Narrow |
| `linear_summary.rs::fetch_summary_evaluated`, `fetch_summary_changes_evaluated`, `fetch_initiatives_filtered` | Roadmap and summary consumers. `S = p(projects,20) + p(initiatives,20) + membership overflow pages after the first 10, in groups of 50`. | Separate summary cache and delta path. Failure affects catalog or roadmap coverage. | Keep |
| `linear.rs::fetch_initiatives`, `collect_drift_evidence_cached` | Program and drift evidence. Initiative pages of 50 where used, plus `W` and history pages for selected issues. | Workspace and applicable historical evidence caches. Missing history prevents the corresponding drift conclusion. | Narrow |
| `linear.rs::fetch_state_changes`, `fetch_named_state_changes`, `fetch_factory_issue_history`, `fetch_department_state_events`, `fetch_ticket_started_at` | Retro, factory ingest, evaluation and drift. `Σp(Eᵢ,100)` plus an identity lookup for each started-at request. | Some consumers retain evidence or cursors. No general shared history cache. Missing or truncated history invalidates the affected measurement. | Narrow |
| `linear.rs::fetch_marker_lines`, `fetch_marker_comments`, `fetch_ticket_marker_comments`, `latest_author_comment` | Retro evaluation, team metrics, Fleet activity. `Σp(matches,50)` per filter or author. | Live except for consumer-level reuse. Per-author reads can multiply by lanes. | Narrow |
| `linear.rs::fetch_issue_updates`, `fetch_open_issues_with_label`, `fetch_open_decisions_without_assignee`, `retro/defects.rs::read_candidates` | Retro and flow metrics, plus library update reader. Filtered connection pages, normally 50 issues per page. | Live. Incomplete results invalidate the particular metric. Retro evaluation has a shared 200-request Linear limit. | Narrow |
| `flow/sources.rs::review_comments`, `comments`, `review_records`, `cached_review_records` | `flow check`, change observation, controller, review gate. `Σp(discovery matches per 20 PRs,100) + Σp(record matches per 20 tickets,100)`. | Controller-only whole-set SQLite cache for one hour. Other consumers can read live. A failed page loses the whole result. | Narrow |
| `flow/sources.rs::cancel_times`, `of_changes` | Flow and controller. Groups of 20 cancelled tickets, paginated at 100. | Live even on a review cache hit. Failed cancellation evidence affects lifecycle facts. | Narrow |
| `tracker.rs::read_ticket`, `ticket`, `review_ticket`, `pull_requests` | `review post`, `merge-ready`, `stats`, `flow ticket-report --reviews`, factory review ingest, Fleet block seeding. `p(Cᵢ,100)` or `p(Mᵢ,100)` plus attachment pages where requested. | No shared per-ticket record cache. Ticket comment reader caps at 50 pages. Failure can prevent a complete ticket read. | Narrow |
| `review/post.rs::post`, `tracker.rs::post_comment`, `ensure_label`, `comment_body`, `remove_label` | Ordinary reviewer post costs prehistory + one create + 0–3 label calls + one readback + posthistory. Disposition omits the final reviewer collision read. Label removal has lookup and mutation. | Live. Global review invalidation before write. A failure after comment creation can leave a committed comment with incomplete verification. | Narrow |
| `review/protected.rs::post`, `read_snapshot`, `tracker.rs::verify_review_post_target`, `read_review_comment` | Protected review. Target check + `p(Cᵢ,100)` + create, then proof by ID + `p(Cᵢ,100)`. Additional GitHub head checks. | Live and protected. Fails closed. Complete consistent history currently required. | Narrow |
| `tracker/history.rs`, `review/approval.rs::read` | `review approval`. Complete issue history pages for one pinned issue. | Live, bounded by approval expiry and caller deadline. Missing history forbids proof. | Keep |
| `tracker.rs::read_completion`, `complete_with_date`, `plan/observe.rs::read_close`, `close_ticket`, `close_ticket_before` | Plan reconciliation and controller. One state read, plus one update if necessary, plus explicit verification reads requested by the caller. | Some per-run memoization. Bounded close path uses remaining authorization time. Failure blocks that transition. | Keep |
| `linear.rs::set_project_status`, `set_project_priority`, `set_project_sort_order`, `start_approved`, `project_statuses`, `update_project` | Project commands and automation. Status uses scope lookup + status catalog pages + mutation. Priority/order use one mutation. Approved start adds current-version read and readback. | Live writes. Failure or version mismatch prevents authorization. | Keep |
| `lead/reviews.rs::fetch`, `read`, `cached`, `save` | Lead checks and review duties. Bounded query over eligible issue IDs. | Relay-backed 60 s evidence, 3 s Linear deadline. Missing evidence suppresses dependent duties. | Narrow |
| `problem_report.rs::project`, `open_issue_with`, `create_issue`, `comment` | Problem reporting. Project lookup + duplicate search pages + one create or comment. | Live. Failure must preserve whether a mutation might have occurred. | Keep |
| `linear.rs::auth_status`, `main.rs::run_host_check` | One viewer request. | Separate raw `.send()` bypasses normal admission and event recording. 30 s client timeout. | Remove bypass |

The workspace reader already contains valuable pagination and delta logic. The main changes are sharing the result, rejecting incomplete publication, reducing repeated enrichment and making callers declare whether an old snapshot is sufficient.

### 3.2 GitHub and `gh`

| File and function | Commands and cost today | Cache, deadline, failure | Decision |
|---|---|---|---|
| `reconcile.rs::collect_github_evidence_for_until`, `github_pull_request_args` | `reconcile`, coordinator check/hook. `Σp(Pᵣ,100)` over all or open PRs. | No shared persistent listing. Coordinator supplies a deadline and an 8 MiB output cap. Ordinary path uses unbounded `.output()`. Failure can discard all repositories. | Narrow |
| Same function, branch command | `Σp(Bᵣ,100)` on every run. | Same deadline and failure domain. | **Remove** |
| `fleet/github.rs::PullRequestReads::{read,fetch,open_pull_requests}` | Fleet tick/status, capacity, saturation and PR activity. `b(unique URLs,50)` for detail. Open scan batches repositories together, up to `maxᵣ p(open PRsᵣ,100)` pages for one repository group. | Per-reader memoization, shared source budget, maximum 100 scan pages. A GraphQL error can currently fail a complete scan. | Narrow |
| `fleet/github/changes.rs::change_pull_requests`, `change_page`, `mergeable`, `change_pull_request` | Flow, plan, review gate. Open and recent merged connections at 50 per page, plus up to three reread rounds of `b(unknown,50)` with two-second delays. | Shared 15 s GitHub budget for flow and controller. Failure can lose a repository observation. | Narrow |
| `fleet/github/changes.rs::pushes`, `flow/sources.rs::pushes` | Flow, plan, factory. Up to one REST activity request per PR head branch. | Persistent ETag and retained push data, but a conditional GET still occurs for each branch. Most recent 30 activity entries. | Narrow |
| `fleet/github.rs::main_head`, `main_check_state`, `protected_review_head` | Landing groups, logjam and protected review. One query per queried repository or PR. | Per-consumer reuse. Protected GitHub timeout 15 s. Failure blocks the relevant guard. | Keep |
| `fleet/github/files.rs::markdown_files`, `texts`, `blob_text` | Review gate and merge-ready evidence. Commit/tree lookup + recursive listing + `b(files,100)` + raw blob fallbacks. | 30 s review GitHub budget where configured. Bounded depth, 5,000 files, four concurrent query batches. Failure prevents evidence qualification. | Narrow |
| `fleet/github/drafts.rs::draft_changes` | Draft timeline evidence. Groups of 25 PRs and bounded event reads. | Uses the reader deadline. Incomplete timeline cannot prove a historical state. | Keep |
| `lead/evidence.rs::fetch_missing`, `prefetch`, `batch` | Lead checks and coordinator enrichment. GitHub GraphQL via `gh`, groups of up to 32 pulls. | Relay cache, 60 s freshness, prefetch calls capped at 3 s or remaining time. Failure loses lead enrichment. | Narrow |
| `fleet/activity/live.rs::branch` | Fleet activity and agents. `gh pr list` for branch/worktree observations, potentially per lane. | Host probe budget and activity reuse. Missing evidence affects branch activity. | Narrow |
| `factory/ingest/repo.rs::read_pull_page`, `visit_recent_pulls`, `older_open_heads`, `read_mergeability`, `read_pull_events`, `read_checks` | Factory ingest. Recent pull pages at 100, older open head discovery, mergeability and check/event pages per selected pull, plus push reads. | Ingest cursor, 10 s GitHub reader for pushes. Raw `gh` calls lack a common aggregate deadline. Failure can invalidate the repository adapter. | Narrow |
| `factory/ingest/controller.rs::merge_commit` | Controller journal enrichment. One lookup per applicable merged PR. | Journal deduplication. Raw command has no common source budget. | Narrow |
| `program_review.rs::check_scope`, `request_github_repository` | Program scope validation. One repository request per named repository. | 20 s per request. Failure affects scope validation. | Keep |
| `hygiene.rs::pull_request_group`, `fetch_github_pull_request` | Hygiene. Up to one GraphQL request per linked PR. | 20 s client timeout. Group availability can be lost. | Narrow |
| `retro/live.rs::run_github`, `pull_requests`, `pull_request`, `main_commits`, department evidence | Retro snapshot, delta and evaluation. Pull-list pages, individual PRs, commit pages and check-run pages per commit. | 15 s per `gh` invocation, some historical reuse. Partial history invalidates relevant measurements. | Narrow |
| `team_metrics/github.rs::guarded_graphql`, `team_metrics/github_http.rs::send`, `retro/eval/github.rs` | Team metrics and guarded evaluation. Bounded pages, selected historical PRs and repository queries. | Existing persistent request/ETag guard, 40 requests and 1,000 cost units per hour, 20 s HTTP timeout. | Keep guard, share transport |
| `review/mod.rs::provenance`, `main.rs::run_host_check` | `review post` visibility lookup when omitted, and GitHub authentication status. One CLI invocation each. | No general response cache or common subprocess deadline. | Narrow |
| `program_review.rs::github_cli_token`, `fleet/capacity/live.rs::github_token`, `team_metrics/github_http.rs::local` | Credential discovery using `gh auth token`. | Credential retrieval rather than a declared data query. Capacity path bounds the subprocess at 3 s. | Keep one credential adapter |

The existing GitHub client, its input validation, batching, reset handling and conditional requests should become the single implementation. A `gh --paginate` invocation hides the actual page count and cannot enforce admission page by page. Replace data-fetching uses with controlled HTTP operations.

### 3.3 Relay and its Redis store

| File and function | Commands and cost today | Cache, deadline, failure | Decision |
|---|---|---|---|
| `program_store.rs::connect`, `get`, `list`, `put`, `put_with_events`, `event_lines`, round and delete methods, `program_registry.rs` | Program, scope, plan, factory, flow, coordinator, lead and automation. One logical read per document/list and writes per revision or event batch. | Authoritative Relay documents, registry 10 s default. Failure prevents resolution or revision-checked mutation. | Keep |
| `fleet/lane_scope.rs::read_all`, `read`, `read_ticket_lists`, `read_versioned`, `write`, `clear` | Scope, Fleet assignment, flow, coordinator and lead. One batch read or individual lane operation, plus revision-checked writes. | Authoritative live state. A batch failure can currently lose all assignment knowledge. | Narrow |
| `fleet/live.rs::read_snapshot`, `read_lane_records`, `read_metrics_health`, `read_heartbeats`, `closed_registration_history` | Fleet status/tick, agents, coordinator. Registry, registration, activity, pause, scope, heartbeat and selected-lane reads. Mostly batched, with scans or history dependent on returned records. | Fleet host timeout defaults to 20 s. Broad source errors can invalidate multiple lanes. | Narrow |
| `fleet/live.rs::read_session_turn_page`, `collect_receipts`, `fleet/tick/pr.rs::read_work_events`, `agent_msg_events_page` | Tick, cycle evidence and PR attribution. Two stream range reads for a turn page, bounded at 500 events, plus paginated work-event and receipt history. | Ledger cursors and coverage markers. Gaps must not become empty history. | Keep, isolate gaps |
| `fleet/tick/live.rs::assignments`, `need_ready_tickets`, `drain_done`, `fleet/assign.rs::AssignBus`, `fleet/assign/block.rs` | Tick and assignment. Assignment reads, lane events, claims, sends and receipts. Costs depend on selected lanes, ticket batches and actions. | Tick defaults to 45 s total with a 5 s commit reserve. Multiple paths can read the same state. | Narrow |
| `fleet/open_prs.rs::read`, `write` | Tick publishes and status consumes program PR evidence. One GET or SET. | Two tick intervals of usable coverage. | Keep |
| `fleet/activity/live.rs`, `fleet/contract/relay.rs`, `fleet/ledger/{assign_rows,capacity}.rs`, `fleet/saturation.rs` | Activity, contracts, capacity and saturation. Selected lane snapshots, history and roster reads. | Caller/host deadlines, ledger reuse. Missing input affects corresponding activity or capacity facts. | Narrow |
| `flow/sources.rs::of_changes`, `escalations`, `coordinator/live.rs::collect`, `relay_identity.rs::current` | Flow, plan and coordinator. Scope lists, escalation reads, registration and identity checks. | Flow Relay timeout 10 s. Coordinator uses remaining source budget. Identity failure must prevent unauthorized action. | Narrow |
| `factory/stream.rs::lines`, `append`, `put`, `put_flow_round`, `get_flow_round`, `delete`, `factory/ingest/lane.rs` | Factory, plan and flow. Reads and watched transactions over documents, event indexes and batches. | Authoritative records. Connection timeout supplied by caller. Transaction contention may repeat work. | Keep, bound retries |
| `lead.rs`, `lead/{assignment,recovery,resume,role_stop,native,epochs,cleanup}.rs` | Lead check, stop, recover and assignment. Work snapshots, registration, epoch reads, recovery stream and claim operations. | Live and persisted evidence with operation-specific deadlines. Failure blocks dependent recovery or action. | Keep, consolidate |
| `lead/{evidence,reviews,sources/journal,codex_wake/request,declared_build,declared_child,declared_execution}.rs` | Lead evidence, wake, declared work and child records. GET/MGET, HMGET, stream pages, watched writes and atomic scripts. | Existing evidence TTLs and journals. Some adapters return absent values on transport failure. | Narrow |
| `halt.rs`, `halt/wait_journal.rs`, `team_metrics/history.rs::read_history`, `retro/eval/relay.rs` | Halt/wait, work-event metrics and retro evaluation. Stream and history pages, journal lookups and conditional writes. | Journal/cursor state. Team history normally 10 s a page. Missing evidence must retain its reason. | Keep, isolate gaps |
| `automation/live.rs`, `scope_cli.rs`, `review/caller.rs`, `plan/cli.rs`, `main.rs` | Claims, caller binding, program changes, escalation and assignment operations. One or more authoritative reads and writes per target. | Caller deadlines, revision/identity rules. | Keep |
| `bin/code_lead_eval/{c2,live,live_wait_journal}.rs` | Evaluation harness accesses isolated Relay/Redis and launches CLI children. | Harness-specific deadlines and streams. | Keep isolated, count child requests |

Relay access through `agent-msg` and `relay_core` belongs behind the same boundary as direct Redis access. A missing record, an unreadable record and an unavailable store must remain distinguishable.

### 3.4 Prometheus and metrics HTTP

| File and function | Commands and cost today | Cache, deadline, failure | Decision |
|---|---|---|---|
| `fleet/live.rs::PromHttp::{get,query,query_at}`, `PrometheusSeries::host_series` | Fleet status/tick, agents and coordinator. Six ordinary instant queries per host, plus optional probe-failure diagnostics. | No shared query cache. Host timeout normally 20 s. A failed query can discard the complete host series. | Narrow |
| `fleet/capacity/live.rs::query_value`, `query_value_at`, `read_headroom`, `measure`, `fleet/tick/live.rs` host samples | Capacity, saturation and tick. Multiple distinct expressions per host, window and evaluation time. | Caller deadline, some shared GitHub data. Missing measurements affect capacity and throttle decisions. | Narrow |
| `fleet/ledger/capacity.rs`, `fleet/saturation.rs` | Capacity lifecycle and saturation source reads. Distinct window queries and live work observations. | Ledger history plus live samples. | Narrow |
| `retro/cost.rs::query`, `collect`, `retro/eval/github.rs::read_prometheus_range` | Retro metrics and evaluation. One request per distinct expression/window. | 15 s instant query, 10 s range query. Missing source invalidates that measurement. | Keep, deduplicate |
| `main.rs::fetch_metrics_text`, `run_agents`, `run_host_check`, `run_build_status`, `host_hygiene.rs::federate_metrics_url`, `http_text.rs::fetch_text` | Agents, host check and build status. One federation/exporter request per configured URL. | 15 s caller timeout, bounded text transport including the platform-specific curl implementation. | Keep |

Other remote processes, including `agents/probe.rs`, `flow/hosts.rs::ssh_cat` and host activity probes, remain separate bounded host observations. They must participate in the same evidence and deadline model. They must not become alternative paths to uncounted GitHub or Linear data.

---

### 4. Source layer
### 5. Consumers declare their evidence requirements

An evidence dependency names a source, entity, fact and freshness policy.

```rust
pub(crate) enum Requirement {
    FreshComplete,
    FreshPositive,
    DisplayWithin(Duration),
}

pub(crate) struct Dependency {
    fact: FactKey,
    requirement: Requirement,
}

pub(crate) enum Decision<T> {
    Established(T),
    Unverified(Vec<EvidenceGap>),
}
```

A positive fact means an observed record exists. A negative conclusion usually needs complete coverage. Each decision function takes the evidence it needs, rather than a command-wide `healthy` flag.

Reporting may show historical values with their age. Ownership changes, protected review verification, completion, merge authorization and automated actions require fresh evidence.

### 5.1 Coordinator

Replace `Inventory.evidence_complete` as a decision input with separate coverage for:

- Scope membership and ticket lifecycle.
- Assignment and pause state per lane.
- Attachment completeness per ticket.
- Open PR ownership per relevant repository.
- Branch ownership per unresolved candidate.
- Individual lane activity and idle proof.

The collection order is:

1. Resolve program, binding, roster and fresh workspace concurrently where independent.
2. Compute membership and assignment evidence.
3. Read applicable open PR evidence.
4. Exclude completed, assigned, started, already-PR-owned and otherwise ineligible candidates.
5. Resolve branch ownership only for the remaining candidates.
6. Evaluate each decision from its declared dependencies.

| Conclusion | Required evidence |
|---|---|
| Assigned ticket belongs to the program | Fresh scope and workspace membership |
| Lane already has work | Fresh lane assignment or positive observed work |
| Lane is idle | Required activity, history and identity evidence for that lane |
| Candidate is unowned | Complete assignment coverage, attachments, relevant PR and branch ownership |
| No ready work exists | Complete coverage of all remaining eligible candidates and prerequisites |
| Blocks/chunks lane needs assignment | Existing mode-specific ownership and idle rules, without a ready-queue scan |

A branch timeout cannot make scope membership unverified. It can make a particular candidate's ownership unverified. A different known-ready candidate remains actionable if its own requirements are satisfied.

If every candidate genuinely depends on unavailable evidence, the completion conclusion remains `UNKNOWN`, with the affected candidates named. That is an honest refusal.

### 5.2 Fleet tick

Keep `TickSources`, `TickFacts`, `DefectScope` and the ledger. Change the source result granularity and settlement rules.

A defect identifies both its location and its affected fact.

```text
Relay.Scope(titan:workspace:lane-3)
Prometheus.HostBusy(titan)
Prometheus.CompileTime(titan:workspace:lane-7)
GitHub.PullRequest(repository, 123)
Linear.Ticket(issue_id)
```

`FleetReport::settle_evidence` evaluates the dependencies of each classification and action. A host-level metric defect invalidates a host-level capacity result. It does not automatically invalidate eleven lane classifications.

Examples:

| Failure | Degraded | Preserved |
|---|---|---|
| One malformed lane scope | That lane's ownership and actions requiring it | Other scopes and independently observed activity |
| Host busy ratio missing | Host capacity, throttle and admission decisions | Lane activity, assignments and PR evidence |
| Compile series missing | Build-duration facts requiring it | Host busy and unrelated lane classes |
| One PR fetch fails | That PR's stale-work conclusion | Other PRs and independent lane observations |
| Registry unavailable | Enumeration completeness and decisions requiring the roster | Previously established independent facts, explicitly dated |

Continue to expose partial report coverage. Remove the implication that a partial report makes every row incomplete.

Identity admission, an unavailable authoritative roster and an unwritable action ledger can still prevent the corresponding command effects. A diagnostic must explain which prerequisite failed.

### 5.3 Plan controller

`plan/observe.rs::Live::observed` retains one observation per run.

- Workspace access remains cache-only under `FR-076-AC-29`.
- The controller reads a persisted GitHub change index and advances it incrementally.
- Review and cancellation evidence comes from the shared per-ticket store.
- The pack determines which facts need enrichment.
- A missing review record leaves only review-dependent moves pending.
- A closure operation uses live state, its own bounded mutation allowance and any required verification.
- A move requiring complete group coverage cannot proceed on a partial group.

A skipped move names the missing fact and the next eligible refresh. A successful controller invocation cannot silently report that all work was considered when evidence was deferred.

### 5.4 Review post

Use a dedicated review observation, separate from general ticket comments.

1. Resolve the ticket and obtain all records relevant to duplicate detection, SR allocation and the requested round.
2. Validate the proposed record.
3. Reserve the remaining mutation and proof budget.
4. Mark that ticket's review generation dirty.
5. Post once.
6. Verify the returned comment by immutable ID.
7. Resolve competing records for the allocated SR.
8. Publish the verified result or retain a dirty generation for recovery.

Protected review additionally verifies workspace, issue, author, operation, current PR head, expiry and consistency with the required record history.

A lost response after a mutation is `CommitUnknown`. Persist enough evidence to reconcile the operation. Never automatically repeat `commentCreate`.

### 5.5 Flow check

Reuse the same change and review stores as the controller. A live flow check may refresh an expired workspace under its own budget.

The rules determine which evidence is required. Cancellation history, pushes, reviews, escalations and assignments are read only when needed.

A GitHub repository failure produces incomplete enumeration for that repository. Existing PR subjects from other repositories remain assessable. A missing review observation is an unavailable review fact, never a fabricated `review_recorded = false`.

---

### 6. Incremental reads and persistent cache

### 6.1 Persistent identity
### 7.2 Proposed command ceilings

These are new acceptance targets. They are not claims about measurements already achieved.

Let:

- `ΔP` be new or changed PRs requiring enrichment.
- `ΔT` be tickets with newly discovered associations or changed review evidence.
- `ΔC` be changed structured-record pages.
- `ΔX` be changed cancellation facts.
- `D` be actual due mutations.
- `U` be unresolved branch candidate/repository pairs.
- `Q` be distinct required metric expressions.
- `GΔ` be the successful GitHub change-page count, including the overlap page.
- `WΔ` be the existing bounded workspace delta cost.
- `F` be the number of explicitly scheduled repair pages.

The changed set is derived from provider revisions, successful cursors and local invalidation. It cannot be defined as “everything we decided to read.”

| Command | Linear ceiling | GitHub ceiling | Relay / Prometheus ceiling |
|---|---|---|---|
| `plan controller` | `1 + ΔC + b(ΔP,20) + b(ΔT,20) + b(ΔX,20) + F + mutation/proof calls` | `GΔ + required changed-head reads + targeted guard batches` | One program/event observation and bounded assignment/escalation batches. |
| `flow check` | Controller observation formula + applicable `WΔ` | Same incremental change reader | One program, event, lane and escalation observation per required scope. |
| `coordinator check` | At most one shared workspace operation, plus explicitly requested targeted facts | `GΔ + b(U,20)` for first branch pages, with a separate two-page-per-candidate maximum | One scoped Relay observation plus at most `Q + 1` metrics requests for the host set. |
| `fleet tick` | One shared workspace operation plus changed author/ticket batches | Change pages + `b(changed required PR details,50)` | One roster/scope batch, bounded event pages, required action calls, and distinct metric expressions. |
| `review post` | `p(Mbefore,100) + 1 + label calls + 1 + p(Mcollision,100)` for a reviewer | At most one visibility lookup when needed | Caller/binding reads where required. |
| Protected review | Target verification + complete relevant history + create + proof + complete consistent relevant history | Existing live head checks, at most three across successful post and readback | Existing protected caller proof. |
| `review merge-ready`, `gate`, `stats`, `approval` | Changed record batches or the explicitly requested complete proof pages | One targeted PR lookup and immutable evidence cache misses | Required caller or binding lookups. |
| `next`, `issues`, `search`, `scope report`, `chain`, `orphans`, `project-chunk`, `logjam` | Zero on a valid shared cache hit, otherwise one `WΔ` | Only requested status facts | Required program/scope lookups. |
| `roadmap`, program validation | Zero on a valid summary hit, otherwise `SΔ` | At most one validation per changed repository | One document/list operation per requested program. |
| `fleet assign`, block assignment | Shared workspace plus targeted tickets and declared mutations | Required ownership and PR checks only | Revision reads, claims, writes and receipts per target. |
| Factory ingest | Changed issue history and record pages | Changed pulls, required events and checks | Cursor reads and accepted event batches. |
| Retro, team metrics, drift, hygiene | Changed or explicitly requested historical pages | Changed or explicitly requested historical pages | Required windows, source queries and history pages. |
| Host, agents, build, lead, halt | Only declared ticket or identity probes | Only declared PR or identity probes | One observation per distinct requested key, host probe or expression, plus explicit effects. |
| Project mutations, automation, problem reporting | The operation formulas in §3.1 | Only explicit validation | Required revision claims and receipts. |

The generated command catalog must cover every externally enabled command variant, including cadence children, command aliases and the native provider path.

Initial hard limits for scheduled enrichment:

| Source | Ordinary controller run | Deferred bootstrap/repair |
|---|---:|---:|
| Linear observation | 8 requests maximum | Included in the same eight |
| GitHub | 32 requests maximum | Included in the same 32 |
| Relay | 16 logical read round trips | Explicit action calls separately declared |
| Prometheus | Only if requested by the command | No automatic enrichment |

A complete unchanged controller run targets **at most one Linear request** and a small number of GitHub watermark requests proportional to repository groups. If another process already performed a sufficiently fresh change observation, the Linear count is zero.

For `flow check`, the unchanged target is one review change query plus the workspace delta when it actually expires. Within the workspace TTL the target is at most one Linear request.

A reviewer post with no more than 100 relevant records and an existing label costs four Linear requests. With label discovery, creation and addition it costs at most seven. Five hundred unrelated comments must not increase either figure.

Full historical exports and explicitly requested exhaustive audits may have costs proportional to the requested history. They still require a declared page ceiling, continuation and visible incomplete outcome.

---

### 8. Quota admission


## Migration and qualification

Keep/narrow/remove in the inventory are the T1/T3 keep/change/delete decisions; no source code is changed here. Existing raw auth-status bypass and repository-wide branch listing are removed. Grouped operation identity is qualified into the exact CLI inventory during implementation and checked for alias/cadence-child coverage before enablement. D084 additionally blocks authoritative deletion/filter-exit conclusions until provider contracts are demonstrated. This spec introduces no provider contract fixture, build, installation or live request.
