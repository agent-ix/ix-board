---
id: FR-034
title: Classify every registered agent lane from fused evidence
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-018"
    type: depends_on
---
# FR-034: Classify every registered agent lane from fused evidence

## Description

The `ix-board fleet status [--json]` command SHALL emit exactly one row for every
registered lane, each with one class: `WORKING`, `IDLE`, `BLOCKED(reason)`, `LOOP`,
`STUCK`, `STALE-ORDER`, `DEAD`, `UNREACHABLE`, `WAITING` or `UNKNOWN`. A lane is an agent session addressed by the relay
address `server:workspace:tab`. The command SHALL compute classes from structured
evidence and SHALL NOT use an LLM or a lane's own message as primary evidence.
The command SHALL emit `UNKNOWN` when current sources cannot establish lane activity.

## Inputs

- **Join key.** The relay address `server:workspace:tab` is the lane identity in all
  three sources below; a record without a resolvable address is a source defect.
- **Relay Redis, read through relay-core:** hook events, order receipts and the
  ordered per-lane assignment list. Event kinds and fields follow the ix-relay
  contract: kinds `pre_tool`, `post_tool`, `prompt`, `blocked{reason}`, `idle`,
  `stop{last_class}`, `session_start`, `session_end`; fields `addr`, `harness`,
  `ts` (milliseconds, relay server time). Receipt states include `Delivered`,
  `Acted` and `AckExpired`. ix-board reads the relay's own list of expired, un-acted orders
  (`Relay::expired_orders`): the relay applies the order deadline and says whether a `Delivered`
  receipt came before expiry, so an order without one is `timed_out`. A list the relay reports as
  `truncated`, rows it `skipped`, and an index that has not started (no `indexed_since_ms`) are
  source defects. The lane registry is the fleet-wide registry assembled from
  leased per-host lists; a lane on an expired host is marked `stale`.
- **Prometheus HTTP API:** the watcher series, namely the relay-resolved `ix_fleet_lane_blocked{reason}`
  per lane (hook and pane evidence already combined by the relay, with reasons
  including `dialog`, `login`, `usage_limit`, `question`, `permission` and `wait_loop`),
  per-lane compiler seconds, `ix_fleet_probe_ok{host,source}`, host busy ratio and capacity.
- **herdr and git/GitHub:** herdr agent state and title, and pull-request head
  movements and commits on the branch of the lane's worktree.
- The [FR-018](./FR-018-agent-activity-verdicts.md) agent verdict where readable.
- **Working window.** ix-board SHALL read the working window, `max_tool_runtime` and
  `no_events_after` from the relay `ix.fleet.config` and SHALL accept no local override of
  them. The documented relay defaults (working window 10m, `max_tool_runtime` 2h,
  `no_events_after` 30m) are defined once in ix-board and used only for a host whose relay
  configuration cannot be read; every row classed with a default carries
  `thresholds_defaulted` and a defect names the cause (FR-034-AC-19).
  Other thresholds are ix-board configuration with defaults: `loop_stops` 3,
  `dead_after` 15m, `max_clock_skew` 30s.
- **Time.** The command SHALL use relay server time for every event comparison.
  Host-local clocks are not used for hook ages.

## Behavior

The command evaluates classes in this order and emits the first that matches:

0. `UNREACHABLE`: a current live host probe failed and no positive owned build, worker or recent progress explains the lane. A stale watcher lease adds a source defect; it never proves a lane or host dead.
1. `DEAD`: the latest event is `session_end`, or the lane has no event, no herdr
   pane and a registry entry older than `dead_after`.
2. `BLOCKED(reason)`: the relay-resolved `ix_fleet_lane_blocked{reason}` for the lane
   gives the reason: `dialog` (relay reasons `dialog` and `permission`), `login`,
   `usage_limit` or `question` (relay reasons `question` and `queued_question`). ix-board SHALL NOT apply its own precedence between
   hook and pane evidence; the relay resolution is the single source of truth, except
   that current activity clears every BLOCKED class as specified below.
3. `STALE-ORDER`: an order to the lane has an `AckExpired` receipt, including
   `timed_out` (no `Delivered` receipt).
4. `STUCK`: a `pre_tool` event has no matching `post_tool` for longer than `max_tool_runtime`.
5. `LOOP`: at least `loop_stops` identical stop actions within the working window, with no intervening prompt or tool progress. Relay reason `wait_loop` alone means WAITING. A named merge/build dependency wait means WAITING.
6. `WORKING`: a `prompt`, `pre_tool` or `post_tool` event is younger than the working
   window, or a `pre_tool` event without a matching `post_tool` is younger than
   `max_tool_runtime`. Hook evidence alone is sufficient. When a lane has no hook
   evidence in the window, `WORKING` requires at least two agreeing weak signals
   from distinct sources among herdr title, pane text and self-report; a single
   weak signal is never sufficient.
7. Current owned running/queued builds or active workers (including monitors) yield `WAITING`. Recent owned completions or branch commits yield `WORKING`. Current work evidence reconciles hook silence, stale leases and repeated stops. It also clears every BLOCKED reason; STALE-ORDER remains actionable. A latest prompt/tool hook inside the working/runtime window and newer than the durable pane change clears a block to WORKING. First-poll or equal-time evidence cannot establish that ordering. A changed execution/wait pane clears it to WORKING/WAITING; a first or unchanged observation does not. A changed prompt alone is not execution evidence. Without positive activity the limit persists until the relay clears its current banner, with no independent time expiry in ix-board.
8. `IDLE`: a current prompt with readable sources proving no owned builds or unfinished workers. Missing work sources yield `UNKNOWN`. A stale registry with no current evidence yields `UNKNOWN` with a source reason.

When a lane's evidence is missing, stale or failed, the command SHALL class the lane
by these rules using the evidence available and SHALL add a source-defect row naming source,
host, lane, reason and observation time (the run's relay time; a true first-seen time needs the
fleet ledger of [FR-039](./FR-039-fleet-ledger.md)). The defect kinds are `missing_lane`,
`missing_host`, `no_events` (a registered lane whose newest event is not `stop`, `idle`,
`session_end` or `blocked`, matching the relay `ix.fleet.lane.no_events`, and that has emitted no
event for `no_events_after`; a quiet lane never carries it),
`relay_activity_absent` (the relay holds no activity stream), `host_lane_list_absent` (a host in the registry or
registrations never published a lane list; source availability is unknown), `host_hook_events_absent` (a host has registered
lanes and no hook event from any of them), `series_naming_unverified` (Prometheus is readable but the
always-present `ix_fleet_probe_ok` and `ix_fleet_config` series are both absent under the assumed names), `lane_registry_absent` (no host
lane list exists), `series_absent` (a queried watcher series that must exist returned nothing on
any host), a registration with no resolvable address or that does not decode (an
`unreadable_source` row naming its id),
`stale_source` (a source older than twice its scrape or push interval),
`clock_skew` (relay server time and the ix-board clock differ by more than
`max_clock_skew`) and `unreadable_source` and `stale_host_registry`. When the relay thresholds cannot
be read, the command SHALL class lanes with the documented relay defaults, mark each such row
`thresholds_defaulted` and add a defect. An expired host lane list SHALL remain a source defect even when current work evidence establishes activity. A report with any defect SHALL NOT
state that all hosts or lanes are in target, and its JSON carries `complete: false`.

Each row carries lane, host, class, reason, state age, last event time, the
evidence items used with timestamps and sources, the focus
([FR-037](./FR-037-fleet-focus-and-drift.md)) and the evidence-schema version. The report carries per-host capacity
figures: lanes total, `working` and `not_working` (including `UNREACHABLE`).
A failing host SHALL NOT remove the rows of other hosts.
The command SHALL bound each host read by a per-host timeout.
The command SHALL exit non-zero when any defect row exists. ix-board classification
is authoritative for fleet decisions; the relay lane-state series is advisory.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-034-AC-1 | A fixture with N registered lanes yields N rows with a defined class including WAITING and UNKNOWN; unavailable evidence is explicit. | Test |
| FR-034-AC-2 | The preliminary hook classifier (before live-work reconciliation) gives: a `pre_tool`, `post_tool` or `prompt` event inside the working window yields WORKING with no compile, PR or commit signal; one older than the window yields IDLE; no `IDLE(unconfirmed_activity)` subreason exists. | Test |
| FR-034-AC-3 | In the preliminary hook classifier, a lane with no hook evidence is WORKING only with two agreeing weak signals from distinct sources; each single weak signal alone yields IDLE. | Test |
| FR-034-AC-4 | An open `pre_tool` is WORKING until `max_tool_runtime` and STUCK after it; a matching `post_tool` closes it. | Test |
| FR-034-AC-5 | Repeated identical stops without prompt or tool progress yield LOOP; wait_loop alone and a prompt waiting on a named merge yield WAITING; progress interrupts the repetition. | Test |
| FR-034-AC-6 | Without current activity clearing a block, the mapping fixtures give relay `ix_fleet_lane_blocked` reasons `dialog` and `permission` BLOCKED(dialog), `question` and `queued_question` BLOCKED(question), `login` and `usage_limit` their reasons, and a `session_end` DEAD. | Test |
| FR-034-AC-7 | With the relay series reporting a reason that disagrees with raw hook or pane fixtures, the class follows the relay series except for blocks cleared by current activity; the code holds no hook-versus-pane precedence rule. | Test |
| FR-034-AC-8 | An order with `AckExpired` and a `Delivered` receipt, and one with `AckExpired` and no `Delivered` receipt (`timed_out`), each yield STALE-ORDER. | Test |
| FR-034-AC-9 | Old state ages and expired watcher leases retain source defects without asserting UNREACHABLE. Recent owned build, worker or commit evidence wins over stale registry data. Only a failed current host probe without positive work evidence yields UNREACHABLE with its source reason. | Test |
| FR-034-AC-10 | A configured lane with no registry record and a configured host with no lanes give `missing_lane`/`missing_host` defects, `complete` false and a non-zero exit. | Test |
| FR-034-AC-11 | The working window equals the value read from the relay configuration; a fixture changing it changes classification and the code holds no second constant (an inspection of the source finds one definition). | Test |
| FR-034-AC-16 | `max_tool_runtime` and `no_events_after` equal the relay `ix.fleet.config` values and ix-board configuration rejects local overrides of them. | Test |
| FR-034-AC-12 | Boundary fixtures at exactly and one second beyond the working window, relay-configured `max_tool_runtime` and `dead_after` classify as specified, and an order is STALE-ORDER only when the relay recorded `AckExpired` (ix-board recomputes no order deadline); configured values override the defaults of the ix-board-owned thresholds (`loop_stops`, `dead_after`, `max_clock_skew`) only, and the relay-owned values (working window, `max_tool_runtime`, `no_events_after`) are read from the relay and cannot be overridden. | Test |
| FR-034-AC-13 | A relay-to-ix-board clock difference above `max_clock_skew` raises `clock_skew` and every age is still computed from relay server time; host-local timestamps never enter an age. | Test |
| FR-034-AC-14 | One host timing out leaves other hosts' rows unchanged and adds an `unreadable_source` defect within the per-host bound. | Test |
| FR-034-AC-15 | Text and `--json` carry the same rows, defects and `complete`; two runs on identical evidence give identical JSON once run-time-dependent fields (run timestamp and state ages) are masked. | Test |
| FR-034-AC-17 | A missing activity stream, a missing lane registry, an unresolved live registration or one that does not decode, and a watcher series absent on every host each add a run-level defect naming the source. A complete host topology read proving both stored pane and session absent classifies a decodable unplaced registration as informational retained history, summarized without a fleet defect. A live pane or an unreadable topology retains `stale_registration`; undecodable registrations remain `unreadable_source`. | Test |
| FR-034-AC-18 | The report carries per-host lanes total, working and not working, with `UNREACHABLE` lanes counted as not working. | Test |
| FR-034-AC-19 | Unreadable Prometheus retains hook evidence using marked documented defaults; a lapsed registration alone yields UNKNOWN, never UNREACHABLE. | Test |
| FR-034-AC-20 | With Prometheus readable and both `ix_fleet_probe_ok` and `ix_fleet_config` absent on every host, one `series_naming_unverified` defect names the expected series; either present suppresses it. | Test |
| FR-034-AC-21 | A host that never published a lane list gets host_lane_list_absent; its lane is UNKNOWN unless current work evidence establishes a class. Missing host hooks produce host_hook_events_absent. | Test |
| FR-034-AC-22 | The relay's expired-order list is mapped per lane address; a `truncated` list, `skipped` rows and an expiry index that has not started (`indexed_since_ms` empty) are each an `unreadable_source` defect on `relay.receipts` and the rows stay; an expired order whose recipient has no registered lane address adds one `destination_gone` defect per recipient naming the lane, listing the order ids and count, and giving a session-lifecycle repair hint; it hides no row. | Test |
| FR-034-AC-23 | The expired-order read is one read-only `Relay::expired_orders` call; a failure to read it is an `unreadable_source` defect on `relay.receipts`, never an empty list. | Test |
| FR-034-AC-24 | Pane-tail fixtures distinguish a Working timer, prompt, build claim and background wait; persisted repeated fingerprints record stale tails and ages without retaining tail text, and first polls are unknown. | Test |
| FR-034-AC-25 | Full-owner running and queued requests yield WAITING despite parent hook silence; terminal requests cannot establish running work; recent completions establish recent progress. Live subagents and internal monitors prevent IDLE. Every row exposes hook silence age, owned running/queued counts, worker activity and admission reasons where available; admission-held queues are WAITING. | Test |
| FR-034-AC-26 | For table-driven fixtures at policy boundaries and with explicitly missing sources, the classifier returns the expected WAITING, VERIFIED-WORKING, SUSPECT, IDLE-CONFIRMED or UNKNOWN verdict for each fixture. | Test |
| FR-034-AC-27 | With stale registry data, the collector probes every configured host and the report retains registry/interim defects. For four old prompt lanes with readable empty worker/build sources the classifier returns IDLE; with recent owner work it returns WAITING or WORKING. | Test |
| FR-034-AC-28 | Branch commit, PR, merge and attributed Linear comment observations retain source availability; an ahead branch with no PR/report crosses the SUSPECT boundary only after the configured interval. | Test |
| FR-034-AC-29 | Versioned JSON and one-line table show the same evidence verdict, evidence phrases and long-wait flag; policy defaults and overrides are validated. | Test |
| FR-034-AC-30 | An hourly cadence self-test compares independent lane ground truth, reports mismatches only to the configured recipient, and preserves 0/1/2 outcomes including unavailable sources and notification failure. | Test |
| FR-034-AC-31 | Every BLOCKED reason (usage_limit, dialog, permission, login, question and queued_question) with current owner builds/queues or workers yields WAITING; recent completions, branch commits or a latest active hook newer than the observed pane change yield WORKING. Changed execution/wait tails clear the block; a current Codex working footer also clears every blocked reason on first or unchanged polls, including above the queued-input editor; changed prompts, expired hooks and absent activity retain the block. STALE-ORDER retains its class under the same activity. | Test |
| FR-034-AC-32 | An order with no recorded recipient activity at or beyond `[fleet] unread_order_age_secs` (default 1800 seconds) yields an `unread_order` report entry naming its identity, recipient, age and queued/delivered transport state. Before that age it adds no entry; an acted or terminal dead-lettered/removed order adds none. | Test |

Background job footers are current work evidence even when the main prompt is empty
and Herdr reports `done`: `general-purpose waiting on 1 shell ...` and positive
`N shells · ↓ to manage` controls yield WAITING (AC-24/25/26). Missing background
coverage cannot prove IDLE. Titles and historical prose alone do not prove work.

For AC-22, an absent destination's expired order remains actionable until its
operator acknowledges the exact original ID and recipient in `[fleet.acknowledged_gone_orders]`.
After acknowledgment, it stops producing a destination_gone
defect once its relay-recorded expiry is at least `[fleet].destination_gone_retention_secs`
old (default 86400). Automatic escalation filing is not acknowledgment. Other IDs
or destinations remain actionable. This is reporting retention, not deletion or proof that mail was read.

For AC-19, a fresh watcher heartbeat reporting metrics publication failure supplies
one host defect naming its transport/OS diagnostic and the macOS Local Network
permission repair when applicable. Its dependent missing thresholds/busy-ratio
series do not multiply that cause. Unrelated hosts and defects remain visible.
An ambiguous lane names its live pane IDs and directs the operator to close one
duplicate or place it in a distinct tab (AC-25/27).

## Dependencies

- ix-relay PR #52 (d6e79fb: fleet-wide lane registry from leased per-host lists, `ix.fleet.config`): hook events with the kinds and fields above, `Delivered`/`Acted`/`AckExpired` receipts, the resolved `ix_fleet_lane_blocked{reason}` including `wait_loop`, per-lane compiler seconds, `ix_fleet_probe_ok`, and `ix_fleet_lane_state` without `unknown`. A divergence changes this requirement.
- The ordered per-lane assignment list is owned by a new ix-relay requirement in PR #52 and is a dependency of [FR-035](./FR-035-fleet-assign.md).
- [FR-018](./FR-018-agent-activity-verdicts.md) supplies the agent verdict; [FR-039](./FR-039-fleet-ledger.md) records classifications.

## Activity verification

Fleet status SHALL additionally emit an `activity` observation per lane, independent of
legacy hook class, using the lifecycle distinction in [FR-018](./FR-018-agent-activity-verdicts.md).
The table SHALL lead with this verdict. Its schema SHALL retain source reasons and nullable
values. Missing evidence SHALL be `UNKNOWN`, never positive proof of work.

The collector SHALL read configured hosts through their configured access or enabled Herdr
machine profiles, even when the relay lease expired. Fresh observations SHALL NOT clear a
`stale_host_registry` defect. A host using a configured interim build-slot limit SHALL remain flagged as `interim_mode`.

The policy keys in `[fleet.activity]` SHALL default to `working_without_progress_secs=2700`,
`long_wait_secs=3600`, `recent_build_secs=1800`, `extended_build_secs=3600`, and
`unreported_branch_secs=3600`. All values SHALL be positive and overridable. Build owners
SHALL match the full lane address (case-insensitive), optionally through an explicit
`owners` mapping; a tab-name or ticket match alone SHALL NOT attribute a request.

The collector SHALL retain only SHA-256 tail fingerprints and observation/change/wait
start times in the ix-board state directory beside the configured ledger. A repeat fingerprint
SHALL mark the tail stale. Working timer ticks SHALL NOT count as output progress.
The first observation SHALL leave tail-change age unknown. A working timer over the
policy threshold without a running build or recent commit SHALL yield `SUSPECT`.
A stale execution/wait tail, or an execution label claiming builds without an owned live
request, SHALL yield `SUSPECT`. A running owned request SHALL yield `VERIFIED-WORKING`
even at an idle prompt; a queued request SHALL yield `SUSPECT` with a queue phrase.
A prompt with no running/queued request SHALL yield `IDLE-CONFIRMED` when these sources
are readable. An unchanged prompt is idle evidence, not a stuck execution signal.
A background wait strictly over the long-wait threshold SHALL set `long_wait`.

The collector SHALL report last branch commit, last merge, PR presence, and last native
Linear comment time attributed by `[fleet.activity.linear_users]` (full lane address to a
lane-exclusive native Linear author ID). Missing author mappings SHALL remain unknown.
Shared author IDs SHALL be refused as ambiguous configuration. Absence SHALL be confirmed
only by a complete native author read. Comment text SHALL NOT count as execution. A branch ahead of `origin/main` with
no PR and no lane report for strictly more than the unreported
threshold SHALL yield `SUSPECT` with `branch ahead of main with no PR and no lane report`.
Unavailable git, GitHub or Linear reads SHALL retain explicit unknown reasons.

`fleet self-test` SHALL independently collect current pane/build/git evidence and compare
it with the fleet report per lane. It SHALL report mismatches to `[fleet.activity].recipient`
when configured, using the relay; it SHALL return 0 for agreement, 1 for mismatches, and 2
for incomplete collection or notification failure. Cadence SHALL accept a `fleet_self_test`
job with a 3600-second default interval and preserve its exit code. No recipient SHALL
be hardcoded. Missing recipients SHALL be an explicit incomplete self-test result.

Ignored producer fields SHALL appear only in structured build diagnostics, counted by record type and deduplicated field shape (array indices do not multiply counts), never in lane reasons or human activity phrases.

Activity source failures SHALL create fleet.activity defects only when they prevent the emitted verdict. Unconfigured optional sources, confirmed not_a_repo directories, unknown/finished children, partial discovery and ignored producer fields SHALL remain structured row diagnostics, never defect reasons or human activity phrases. Positive owned work SHALL remain sufficient when an unrelated source fails. Current execution requires readable pane/build/worker evidence; optional GitHub and Linear reads SHALL NOT block it.

The local worker probe SHALL return named `collection_timeout` partial coverage
before its parent's hard timeout. Partial worker coverage SHALL never prove IDLE.
All completed pane observations SHALL persist before optional branch lookups can
consume the remaining host deadline. Remote probe commands and the wire format
remain unchanged by the local soft-budget option.

For AC-25/27, activity defects carry their host and full lane address in structured
fields as well as a source-specific cause. Missing session-worker evidence names
the requested session and requested/returned session counts. Terminal Completed
or Stopped workers' historical issues do not block IDLE when the remaining
sources and descendant collection are complete; unknown workers still do.

For AC-20/29, each lane's evidence and each text host summary name
`ix_fleet_lane_blocked_ratio`, the conditional blocked-lane count, and whether
always-published watcher telemetry is recent, stale/undated, or unavailable.
An empty conditional series establishes zero blocked lanes only with recent
watcher telemetry. An uninitialized unread-order index remains incomplete and
its diagnostic explains that confirming coverage alone cannot create the index.
