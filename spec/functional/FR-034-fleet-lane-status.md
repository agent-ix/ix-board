---
id: FR-034
title: Classify every registered agent lane from its session turn and checked evidence
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-018"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-053"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-076"
    type: depends_on
---
# FR-034: Classify every registered agent lane from its session turn and checked evidence

## Description

The `ix-board fleet status [--json]` command SHALL emit exactly one row for every
registered lane, each with one class: `WORKING`, `WAITING(reason)`, `IDLE`,
`BLOCKED(reason)`, `LOOP`, `STUCK`, `DEAD`, `UNREACHABLE`, `PAUSED` or `UNKNOWN(reason)`. A row
also carries the `stale_order` flag when an order to the lane expired unacknowledged.
A lane is an agent session addressed by the relay address `server:workspace:tab`.

The primary evidence for a class is the lane session's own turn lifecycle, read from the
session file the harness writes (the Codex rollout or the Claude transcript). Relay hooks,
owned ix-build requests and live child sessions add work facts. Herdr agent status and pane
text are corroboration only: they can raise a contradiction or a blocked dialog, and they
never prove `IDLE`. Every fact is either known, with its observation time and source, or
unknown, with a reason; a missing fact is never read as false or zero. The command SHALL NOT
use an LLM or a lane's own message as primary evidence. It SHALL emit `UNKNOWN(reason)`
when current sources cannot establish the class, and `UNKNOWN` is never consumed as `IDLE`.

Every outside output the command reads is parsed by the source adapter of
[FR-053](./FR-053-fleet-source-contracts.md). A contract violation makes the facts that
output would have produced unknown and is reported as a row defect naming the source and rule.

## Inputs

- **Join key.** The relay address `server:workspace:tab` is the lane identity in all
  sources below; a record without a resolvable address is a source defect.
- **Session turn lifecycle (primary).** The worker probe that reads each host's session files
  ([FR-018](./FR-018-agent-activity-verdicts.md)) returns the parent session's own lifecycle.
  The lane binds to its session by the Herdr agent session id first and the relay registration
  `session_id` second; when neither binds, every turn fact is unknown with reason
  `session_unbound`. The turn facts are: whether a top-level turn is open (a turn start with no
  matching turn end), the turn start and end times, the time of the newest session record of any
  kind (including token counts), each open tool call (a call with no output) with its name and age,
  and the session's live child sessions.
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
  leased per-host lists; a lane on an expired host is marked `stale`. Hook facts are the newest
  `prompt`, `stop`, `pre_tool` and `post_tool` times and the relay blocked series with its age.
- **Prometheus HTTP API:** the watcher series, namely the relay-resolved `ix_fleet_lane_blocked{reason}`
  per lane (hook and pane evidence already combined by the relay, with reasons
  including `dialog`, `login`, `usage_limit`, `question`, `permission` and `wait_loop`),
  per-lane compiler seconds, `ix_fleet_probe_ok{host,source}`, host busy ratio and capacity.
- **ix-build:** each host's `ix-build status` request rows. A row belongs to a lane by its owner,
  parsed with the owner grammar below.
- **Herdr and git/GitHub:** Herdr agent status, title and pane text, and pull-request head
  movements and commits on the branch of the lane's worktree.
- **Working window.** ix-board SHALL read the working window, `max_tool_runtime` and
  `no_events_after` from the relay `ix.fleet.config` and SHALL accept no local override of
  them. The documented relay defaults (working window 10m, `max_tool_runtime` 2h,
  `no_events_after` 30m) are defined once in ix-board and used only for a host whose relay
  configuration cannot be read; every row classed with a default carries
  `thresholds_defaulted` and a defect names the cause (FR-034-AC-19).
  Other thresholds are ix-board configuration with defaults: `stuck_after` 30m,
  `contradiction_window` 2m, `loop_stops` 3, `dead_after` 15m, `max_clock_skew` 30s.
- A session record at most `max_clock_skew` ahead of the report time has age zero. A record
  further ahead has unknown age (`clock_skew`) and cannot establish STUCK or IDLE.
- **Time.** The command SHALL use relay server time for every hook comparison and the
  host clock reported with the probe for session-record ages. Host-local clocks are not used
  for hook ages.

### Build owner grammar

An ix-build owner has either the shape `user@host:label` or an exact lane address
`host:workspace:tab`. For `user@host:label`, `user` and `host` are non-empty and
contain no `@`, `:` or whitespace; `label` is one or more non-empty segments separated by
`:` and contains no whitespace. A request matches a lane when its host equals the lane's
host and its label, or the label's final segment, equals the lane's tab label; both
comparisons ignore ASCII case. A lane-address owner matches only the lane with the same full
address, ignoring ASCII case. `[fleet.activity.owners]` maps a lane address to a list of owner
strings, each parsed with the same grammar, which then match that lane exactly (ignoring case).
An owner of any other shape is an `ixbuild_owner_shape` contract violation that keeps the raw
string ([FR-053](./FR-053-fleet-source-contracts.md)); it never counts as "no match", and it
makes the build facts of every lane on that host unknown. Requests whose owner parses but
matches no lane are listed per host as `unattributed`; they never become a lane's zero.

## Behavior

The command decides each row with one precedence and emits the first class that matches.
The class and the activity verdict are one field.

**Operator pause first.** A row is `PAUSED` when an operator pause of the lane ([ix-relay FR-076](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-076-operator-lane-pause.md)) is in force at relay time. The relay pause record is read once per report and an expired pause is not in force. The row carries the pause (`until_ms`, `reason`, `by`, `at_ms`), its `reason` field is empty, and one evidence item names the pause and the class the other evidence gave. The other rules still run and their result stays in that evidence item. A failed pause read is a relay source defect.

1. **Host and session.** `UNREACHABLE`: the host's current probe failed and no fresh positive
   fact (a session record, hook or owned build inside the working window) exists. A stale
   watcher lease adds a source defect; it never proves a lane or host dead. `DEAD`: the latest
   event is `session_end`, the Herdr pane is gone, or the lane has no event, no Herdr pane and a
   registry entry older than `dead_after`.
2. **Blocked.** `BLOCKED(reason)`: the relay-resolved `ix_fleet_lane_blocked{reason}` for the lane
   is fresh, or the pane shows a dialog while the turn is open. Reasons are `dialog` (relay
   reasons `dialog` and `permission`), `login`, `usage_limit` and `question` (relay reasons
   `question` and `queued_question`). A blocked report older than the session's newest turn
   record is cleared. ix-board applies no precedence of its own between hook and pane evidence
   inside the relay resolution.
3. **Stale order.** An order with an `AckExpired` receipt, including `timed_out` (no `Delivered`
   receipt), sets the row's `stale_order` flag and names the order. It does not replace the class.
4. **Turn open.**
   - an open tool call, an owned ix-build request that is running or queued, or a live child
     session yields `WAITING(tool)`, `WAITING(build)` or `WAITING(child)`, with no time limit
     while that work is verifiably running;
   - at least `loop_stops` identical stop actions within the working window with no intervening
     prompt or tool progress yield `LOOP`;
   - after tool, build and child work, relay reason `wait_loop` yields
     `WAITING(dependency_wait)` only when the turn is open or unknown; a known closed turn with
     known empty work is `IDLE` regardless of the gauge;
   - a session record younger than `stuck_after` yields `WORKING`; the reason names the silence
     age once it passes the working window;
   - silence of at least `stuck_after` with nothing running yields `STUCK` only when the tool,
     build and child facts are known; an unknown fact yields `UNKNOWN` naming that source.
   - an unknown `open_tool_calls` fact does not block a non-IDLE class: recent records still yield
     `WORKING`, and known build or child work yields its matching `WAITING` class.
     Past `stuck_after`, unknown tool calls keep the class `UNKNOWN(open_tool_calls)`.
5. **Turn closed.** An owned running or queued build or a live child yields
   `WAITING`. A build is owned by a lane when its ix-build owner matches the lane, or when a
   live `ix-build run`/`wait` client (local, or `ssh <host> … ix-build run`) carries the lane's
   `HERDR_TAB_ID` in its environment. Pane background footers are not work evidence and never yield `WAITING`. Otherwise the row is `IDLE`, but only when the turn state, the owned builds and the
   children are all known; any unknown one yields `UNKNOWN` naming it.
6. **Turn state unknown.** A `prompt`, `pre_tool` or `post_tool` hook younger than the working
   window, or a `pre_tool` with no matching `post_tool` younger than `max_tool_runtime`, yields
   `WORKING`. An owned running or queued build or a live child yields `WAITING`. When the build and
   child facts are known and empty, the row is `IDLE(turn_unknown_no_owned_work)` with the unread
   turn in its evidence and an `unknown_lane` defect: nothing is running, whatever the turn was.
   Otherwise the row is `UNKNOWN(reason)`. Hooks, Herdr status and pane text alone never yield `IDLE`.

**Contradictions.** After deciding, the command compares the class with every corroborating
source. An `IDLE` or `STUCK` class contradicts: an unattributed build on the
lane's host whose label matches the lane's tab or current ticket; or a `prompt`, `pre_tool` or
`post_tool` hook younger than `contradiction_window` and newer than the known turn close.
`stop` and `session_end` hooks never contradict idle or stuck. A `wait_loop` gauge never
contradicts a known closed turn; its Prometheus scrape timestamp is not lane evidence time.
Any contradiction changes `IDLE` or `STUCK` to `UNKNOWN(contradiction)`, and the row lists both
sides with source and age.

Each row carries lane, host, class, reason, the `stale_order` flag, state age, last event time,
the evidence list (each fact with source, value or unknown reason, and age), the contradictions,
the focus ([FR-037](./FR-037-fleet-focus-and-drift.md)) and the evidence-schema version.

### Defects, notices and exit code

The report separates `defects` from `notices`. A defect is a condition that makes some lane's
row untrustworthy: an unreadable primary source, a host timeout, a contract violation, an
`UNKNOWN` row or a contradiction. A notice is a classified, permanent or informational state that
does not change any row's trust: `destination_gone`, `partial_history`, `stale_registration`,
retained closed-pane history, `unattributed` builds and producer versions with no contract
fixture. Notices never set a non-zero exit. A defect stays on the rows it affects: a failed host,
lane or source never fails the run. The command exits 0 whenever it produced at least one row and
exits 1 only when the relay is unreadable or no row could be produced. The `complete` field is
`false` whenever any defect exists.

### Source defects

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

The report carries per-host capacity figures: lanes total, `working` and `not_working`
(including `UNREACHABLE`). A failing host SHALL NOT remove the rows of other hosts.
The command SHALL bound each host read by a per-host timeout.
The command SHALL exit non-zero only when the relay is unreadable or no row could be produced. ix-board classification
is authoritative for fleet decisions; the relay lane-state series is advisory.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-034-AC-1 | A fixture with N registered lanes yields N rows with a defined class including WAITING and UNKNOWN; unavailable evidence is explicit. | Test |
| FR-034-AC-2 | With the session's turn state unknown, a `pre_tool`, `post_tool` or `prompt` hook inside the working window yields WORKING with no compile, PR or commit signal; one older than the window with no owned build or child yields UNKNOWN, never IDLE. | Test |
| FR-034-AC-3 | Herdr status, terminal title and pane text, alone or together, never yield IDLE: with the turn state unknown and no hook in the window, every combination of them yields UNKNOWN. | Test |
| FR-034-AC-4 | With the turn state unknown, an open `pre_tool` is WORKING until `max_tool_runtime` and UNKNOWN after it; a matching `post_tool` closes it. With the turn open, an open tool call in the session file is WAITING(tool) at every age. | Test |
| FR-034-AC-5 | Repeated identical stops without prompt or tool progress yield LOOP; `wait_loop` yields WAITING(dependency_wait) only for an open or unknown turn after specific work reasons, and a named merge wait yields WAITING; progress interrupts the repetition. A known closed turn with known empty work is IDLE regardless of `wait_loop`. | Test |
| FR-034-AC-6 | Without current activity clearing a block, the mapping fixtures give relay `ix_fleet_lane_blocked` reasons `dialog` and `permission` BLOCKED(dialog), `question` and `queued_question` BLOCKED(question), `login` and `usage_limit` their reasons, and a `session_end` DEAD. | Test |
| FR-034-AC-7 | With the relay series reporting a reason that disagrees with raw hook or pane fixtures, the class follows the relay series except for blocks cleared by current activity; the code holds no hook-versus-pane precedence rule. | Test |
| FR-034-AC-8 | An order with `AckExpired` and a `Delivered` receipt, and one with `AckExpired` and no `Delivered` receipt (`timed_out`), each set the row's `stale_order` flag and leave its class unchanged. | Test |
| FR-034-AC-9 | Old state ages and expired watcher leases retain source defects without asserting UNREACHABLE. Recent owned build, worker or commit evidence wins over stale registry data. Only a failed current host probe without positive work evidence yields UNREACHABLE with its source reason. | Test |
| FR-034-AC-10 | A configured lane with no registry record and a configured host with no lanes give `missing_lane`/`missing_host` defects and `complete` false; the run exits 0 when other rows were produced. | Test |
| FR-034-AC-11 | The working window equals the value read from the relay configuration; a fixture changing it changes classification and the code holds no second constant (an inspection of the source finds one definition). | Test |
| FR-034-AC-16 | `max_tool_runtime` and `no_events_after` equal the relay `ix.fleet.config` values and ix-board configuration rejects local overrides of them. | Test |
| FR-034-AC-12 | Boundary fixtures at exactly and one second beyond the working window, relay-configured `max_tool_runtime` and `dead_after` classify as specified, and an order is STALE-ORDER only when the relay recorded `AckExpired` (ix-board recomputes no order deadline); configured values override the defaults of the ix-board-owned thresholds (`loop_stops`, `dead_after`, `max_clock_skew`) only, and the relay-owned values (working window, `max_tool_runtime`, `no_events_after`) are read from the relay and cannot be overridden. | Test |
| FR-034-AC-13 | A relay-to-ix-board clock difference above `max_clock_skew` raises `clock_skew`; a session record up to that skew ahead of report time has age zero, while a farther-future record yields UNKNOWN(clock_skew), never STUCK or IDLE. Hook ages use relay server time, and host-local timestamps never enter hook ages. | Test |
| FR-034-AC-14 | One host timing out leaves other hosts' rows unchanged and adds an `unreadable_source` defect within the per-host bound. | Test |
| FR-034-AC-15 | Text and `--json` carry the same rows, defects and `complete`; two runs on identical evidence give identical JSON once run-time-dependent fields (run timestamp and state ages) are masked. | Test |
| FR-034-AC-17 | A missing activity stream, a missing lane registry, an unresolved live registration or one that does not decode, and a watcher series absent on every host each add a run-level defect naming the source. A complete host topology read proving both stored pane and session absent classifies a decodable unplaced registration as informational retained history, summarized without a fleet defect. A live pane or an unreadable topology retains `stale_registration`; undecodable registrations remain `unreadable_source`. | Test |
| FR-034-AC-18 | The report carries per-host lanes total, working and not working, with `UNREACHABLE` lanes counted as not working. | Test |
| FR-034-AC-19 | Unreadable Prometheus retains hook evidence using marked documented defaults; a lapsed registration alone yields UNKNOWN, never UNREACHABLE. | Test |
| FR-034-AC-20 | With Prometheus readable and both `ix_fleet_probe_ok` and `ix_fleet_config` absent on every host, one `series_naming_unverified` defect names the expected series; either present suppresses it. | Test |
| FR-034-AC-21 | A host that never published a lane list gets host_lane_list_absent; its lane is UNKNOWN unless current work evidence establishes a class. Missing host hooks produce host_hook_events_absent. | Test |
| FR-034-AC-22 | The relay's expired-order list is mapped per lane address; a `truncated` list, `skipped` rows and an expiry index that has not started (`indexed_since_ms` empty) are each an `unreadable_source` defect on `relay.receipts` and the rows stay; an expired order whose recipient has no registered lane address adds one `destination_gone` notice per recipient naming the lane, listing the order ids and count, and giving a session-lifecycle repair hint; it hides no row and does not set a non-zero exit. | Test |
| FR-034-AC-23 | The expired-order read is one read-only `Relay::expired_orders` call; a failure to read it is an `unreadable_source` defect on `relay.receipts`, never an empty list. | Test |
| FR-034-AC-24 | The pane adapter reports the Codex working and waiting status lines (with elapsed time and background-terminal count), the Claude spinner and background-task footer, and dialogs, from the whole status region rather than the last line, including tails that end in `└ Tip:` lines; a pane fact is never a negative fact. | Test |
| FR-034-AC-25 | Owned running and queued requests yield WAITING(build) whether the turn is open or closed and despite hook silence; terminal requests cannot establish running work; recent completions establish recent progress. Live child sessions and internal monitors prevent IDLE. Every row exposes hook silence age, owned running/queued counts, worker activity and admission reasons where available; admission-held queues are WAITING. | Test |
| FR-034-AC-26 | Table-driven fixtures cover every class and reason, including each unknown input: any unknown build or child fact never yields IDLE, and an unknown turn alone follows rule 6 (IDLE only with known empty build and child facts and a bound session); any known open tool call or owned running build never yields IDLE or STUCK; the result is deterministic. | Test |
| FR-034-AC-27 | With stale registry data, the collector probes every configured host and the report retains registry/interim defects. Four lanes whose turns are closed and whose build and child facts are known and empty are IDLE; with owned work they are WAITING. | Test |
| FR-034-AC-28 | Branch commit, PR, merge and attributed Linear comment observations retain source availability; an ahead branch with no PR/report sets the `unreported_branch` flag only after the configured interval and leaves the class unchanged. | Test |
| FR-034-AC-29 | Versioned JSON and the one-line table show the same class, reason, evidence list, contradictions and long-wait flag; policy defaults and overrides are validated. | Test |
| FR-034-AC-30 | An hourly cadence self-test compares independent lane ground truth, reports mismatches only to the configured `[fleet.activity] recipient` (exit 2 with `notification failed: no [fleet.activity] recipient configured` when none is set and there is something to report), and preserves 0/1/2 outcomes including unavailable sources and notification failure. | Test |
| FR-034-AC-31 | A fresh relay blocked series yields BLOCKED(reason) for every reason (usage_limit, dialog, permission, login, question and queued_question); a blocked report older than the session's newest turn record is cleared and the turn rules decide; a pane dialog while the turn is open yields BLOCKED(dialog). The `stale_order` flag is kept under the same activity. | Test |
| FR-034-AC-32 | An order with no recorded recipient activity at or beyond `[fleet] unread_order_age_secs` (default 1800 seconds) yields an `unread_order` report entry naming its identity, recipient, age and queued/delivered transport state. Before that age it adds no entry; an acted or terminal dead-lettered/removed order adds none. | Test |
| FR-034-AC-33 | With the turn open and no known open tool call, owned build or child, a session record inside the working window yields WORKING even when `open_tool_calls` is unknown; a record older than the window and younger than `stuck_after` still yields WORKING and its reason names the silence age. | Test |
| FR-034-AC-34 | With the turn open, an open tool call, an owned running or queued build and a live child each yield WAITING(tool), WAITING(build) and WAITING(child), at ages beyond `stuck_after` and `max_tool_runtime`. | Test |
| FR-034-AC-35 | With the turn closed, known empty build and child facts yield IDLE; an owned running or queued build or a live child yields WAITING and a pane background footer does not; an unknown build or child fact yields UNKNOWN naming it; an unread turn with known empty build and child facts and no fresh hook yields IDLE(turn_unknown_no_owned_work) plus an `unknown_lane` defect. | Test |
| FR-034-AC-36 | `stuck_after` defaults to 1800 seconds and is configurable: a turn open and silent one second short of it with nothing running is WORKING, and at it is STUCK only when tool, build and child facts are known; an unknown fact yields UNKNOWN naming that fact. | Test |
| FR-034-AC-37 | Herdr `working` and pane status timers never contradict IDLE or STUCK. IDLE or STUCK with a matching unattributed build or a `prompt`, `pre_tool` or `post_tool` hook newer than the known turn close and younger than `contradiction_window` becomes UNKNOWN(contradiction); `stop` and `session_end` never contradict. A `wait_loop` gauge never contradicts a known closed turn because its Prometheus scrape timestamp is not lane evidence time. | Test |
| FR-034-AC-42 | A relay metrics-health read retries once after a deadline cut; a repeated failure or truncated/undecodable scan is reported as the `relay_metrics_unavailable` notice and does not change lane classifications. | Test |
| FR-034-AC-43 | With known turn/build/child facts, unavailable relay activity, registrations or blocked-gauge reads leave each lane's class determined by turn facts; the run has one relay source defect and no per-lane UNKNOWN solely from the outage. An IDLE row lists missing hook corroboration in evidence. | Test |
| FR-034-AC-38 | `destination_gone`, `partial_history`, `stale_registration`, retained closed-pane history, unattributed builds and unlisted producer versions appear under `notices` and give exit 0 with `complete` true; an unreadable primary source, an UNKNOWN row or a contradiction appears under `defects` with `complete` false and exit 0 while any row was produced; a run with an unreadable relay or no row exits 1. | Test |
| FR-034-AC-39 | Owners `user@host-a:qsl-gate` and `user@Host-A:qsl-gate` match lane `host-a:QSL:qsl-gate`; `user@node:APP:node-codex-0` matches tab `node-codex-0` on host `node` by its final segment; a repository-name label matches no lane and is listed as unattributed; a configured owner list maps a lane to each listed owner; an owner without `@` or `:` is an `ixbuild_owner_shape` violation that keeps the raw string and makes that host's build facts unknown. | Test |
| FR-034-AC-40 | A lane binds to its session by the Herdr agent session id, then by the relay registration `session_id`; with neither, every turn fact is unknown with reason `session_unbound` and the row is never IDLE. | Test |
| FR-034-AC-41 | A contract violation from any source adapter makes the facts that output would have produced unknown with reason `contract_violation` naming source and rule, and adds a row defect naming the same source and rule; it never produces a false or zero fact. | Test |
| FR-034-AC-44 | On each host the collector lists `ix-build run`, `ix-build wait` and `ssh … ix-build run` client processes and reads each one's `HERDR_TAB_ID`; a lane whose tab owns a live client is WAITING(build) whatever the ix-build owner string is and whichever host runs the build. ix-build worker and watchdog processes are not clients. Process evidence alone makes the build fact known when `ix-build status` is unreadable. | Test |
| FR-034-AC-45 | A lane with an operator pause in force at relay time is `PAUSED` whatever its other evidence, before and after the host evidence join; the row carries `pause` with `until_ms`, `reason`, `by` and `at_ms`, an empty `reason`, and an evidence item naming the pause and the class the other evidence gave. A pause past its `until_ms` is not read. A `PAUSED` row is not an `unknown_lane` defect, and the text output shows `PAUSED` with the end time, writer and reason. | Test |

Pane text, pane background footers, pane status timers and Herdr agent status are not work
evidence: a pane that reads `Working (12h)` or `waiting on background terminal` says only that a
turn is open, not that the lane is building. They never yield `WAITING` and never contradict
`IDLE` or `STUCK`. Titles and historical prose do not prove work either.

For AC-22, an absent destination's expired order remains actionable until its
operator acknowledges the exact original ID and recipient in `[fleet.acknowledged_gone_orders]`.
After acknowledgment, it stops producing a destination_gone
notice once its relay-recorded expiry is at least `[fleet].destination_gone_retention_secs`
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

Each row SHALL carry its evidence list: every fact the precedence read, with source, value or
unknown reason, and age. The table SHALL lead with the class. The schema SHALL retain source
reasons and nullable values. Missing evidence SHALL be unknown, never positive proof of work
and never proof of idleness.

The collector SHALL read configured hosts through their configured access or enabled Herdr
machine profiles, even when the relay lease expired. Fresh observations SHALL NOT clear a
`stale_host_registry` defect. A host using a configured interim build-slot limit SHALL remain flagged as `interim_mode`.

The policy keys in `[fleet.activity]` SHALL default to `stuck_after_secs=1800`,
`contradiction_window_secs=120`, `long_wait_secs=3600`, `recent_build_secs=1800`,
`extended_build_secs=3600`, and `unreported_branch_secs=3600`. All values SHALL be positive
and overridable. Build owners SHALL match lanes by the build owner grammar above, optionally
through the explicit `owners` list mapping; a ticket match alone SHALL NOT attribute a request.

Pane text is reported for display and for dialogs only. The pane adapter of [FR-053](./FR-053-fleet-source-contracts.md)
classifies every line of the bottom status region and reports the Codex status line (working or
waiting on background terminals, with elapsed time and terminal count), the Claude spinner and
background-task footer, and any dialog. A dialog while the turn is open yields `BLOCKED(dialog)`;
the status line, status timer and background-task footer do not change the class. A visible prompt is not an idle signal, and a missing status line is never
a negative fact. The collector SHALL retain only SHA-256 tail fingerprints and
observation/change times in the ix-board state directory beside the configured ledger; the
first observation leaves tail-change age unknown. A wait strictly over the long-wait threshold
SHALL set `long_wait`.

The collector SHALL report last branch commit, last merge, PR presence, and last native
Linear comment time attributed by `[fleet.activity.linear_users]` (full lane address to a
lane-exclusive native Linear author ID). Missing author mappings SHALL remain unknown.
Shared author IDs SHALL be refused as ambiguous configuration. Absence SHALL be confirmed
only by a complete native author read. Comment text SHALL NOT count as execution. A branch
ahead of `origin/main` with no PR and no lane report for strictly more than the unreported
threshold SHALL set the row flag `unreported_branch` with `branch ahead of main with no PR and
no lane report`; it does not change the class.
Unavailable git, GitHub or Linear reads SHALL retain explicit unknown reasons.

`fleet self-test` SHALL independently collect current pane/build/git evidence and compare
it with the fleet report per lane. It SHALL report mismatches to `[fleet.activity].recipient`
when configured, using the relay; it SHALL return 0 for agreement, 1 for mismatches, and 2
for incomplete collection or notification failure. Cadence SHALL accept a `fleet_self_test`
job with a 3600-second default interval and preserve its exit code. No recipient SHALL
be hardcoded. Missing recipients SHALL be an explicit incomplete self-test result.

Ignored producer fields SHALL appear only in structured build diagnostics, counted by record type and deduplicated field shape (array indices do not multiply counts), never in lane reasons or human activity phrases.

Activity source failures SHALL create fleet.activity defects only when they prevent the emitted class. Unconfigured optional sources, confirmed not_a_repo directories, unknown/finished children, partial discovery and ignored producer fields SHALL remain structured row diagnostics, never defect reasons or human activity phrases. Positive owned work SHALL remain sufficient when an unrelated source fails. IDLE requires known turn, build and child facts; optional GitHub and Linear reads SHALL NOT block it.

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
