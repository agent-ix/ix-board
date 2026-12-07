---
id: FR-054
title: Check coordinator obligations and bound Claude stop reminders
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-034"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-001"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-037"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-072"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-076"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-057"
    type: depends_on
---
# FR-054: Check coordinator obligations and bound Claude stop reminders

## Description

`coordinator check --program NAME --json` SHALL observe explicitly configured program lanes,
assignments and scoped readiness without committing fleet ticks, consuming escalation rungs,
completing assignments or sending messages. It MAY persist its own observations and cached report.
`coordinator hook --program NAME` SHALL adapt that cache to Claude's Stop protocol. Its explicit
`--refresh` mode SHALL validate the main coordinator's exact native session/pane hint before a
bounded refresh, then require a new fresh binding for the same caller before any reminder claim.
When that hint is absent or mismatched, refresh mode MAY perform one bounded leased-directory
lookup of the configured coordinator's genuine native session and pane. Only an exact current
caller match authorizes the full supervised refresh; it never authorizes a reminder claim.
Non-Stop, subagent, continuation and observation-mode inputs SHALL skip that lookup. The directory
preflight and full refresh share the configured deadline. No inherited, focused or guessed pane
association is accepted. The last verified hint survives failed checks but never authorizes a claim. Installation SHALL
default to observation mode and preserve existing hooks and the configured check-in cadence.

The guard reads its program from the program registry of [FR-019](FR-019-program-scope-check.md):
`[programs.<P>]` names the ProgramScope TOML file and `enforce`, the scope file names the
coordinator's three-part relay address, and `[coordinator]` holds only the persistent state path.
The guard SHALL refuse a configuration that still has `[coordinator.programs]` with an error
that names the registry. The adoption revision SHALL hash only what the adoption baseline depends on: the program
name, the coordinator and the set of worker lane addresses. The guard SHALL also compute a
membership revision of the program's Linear team, projects and repositories, which the check reads.
A cached report and its idle runs SHALL be valid only for the adoption revision and the membership
revision they were observed with, so editing either resets them; editing membership SHALL NOT
invalidate an adoption baseline. The scope's explicit projects and lanes fence the check. Missing or
ambiguous scope, identity, source coverage or ownership SHALL remain UNKNOWN. The live collector
reuses the fleet's turn-first classification, bounded workspace snapshot and ready queue. A ready
candidate already assigned, started, attached to an open PR or represented by a live branch is
not unowned work. NO_READY_WORK requires complete scope, lane, assignment, blocker, PR and branch
inventory; it is scoped absence of unowned ready work, never permission to widen scope.
An empty fleet queue alone SHALL NOT establish free worker ownership when unresolved relay
orders or receipts exist. Typed pending expected tickets reserve candidates without fabricating
queue entries; missing order attribution or coverage SHALL suppress uncertain staffing.
An order whose consumption the relay never confirmed SHALL be settled only by later evidence
from the recipient lane's current session, never by evidence from another session.

`coordinator adopt --program NAME --roster FILE --timeout 30s --json` SHALL establish an explicit
current ownership baseline only for the genuine configured coordinator. Its bounded version-one
JSON names one or more status requests and attests `complete_held_and_queued: true` and
`staffing_paused: true`. Every configured lane explicitly names its current worker session,
status-reply agent, all held and queued ticket IDs, evidence references and expected plan version.
The required plan-version value is tagged `never_written` or `version` with its numeric version;
missing or null values never imply emptiness. A status reply alone does not establish native
identity or complete held work. Each lane SHALL have its own fresh reply: the
freshest reply from the lane's current session agent to any status request the genuine coordinator
created within 45 minutes, submitted after that request and within 45 minutes. Several requests
MAY together cover the roster; a lane without such a reply refuses adoption. Requests by anyone
else are ignored. `coordinator adopt --program NAME --request-status [--missing-only]` SHALL send
a status request from the genuine coordinator session to the scoped lanes, or only to lanes without
such a reply, and record it for later draft and adoption. Preserve foreign held/queued work
when reconciling the current record. New staffing writes remain paused during adoption; current workers keep working.

Adoption SHALL preflight every lane, recheck versions, write explicit FR-072 SET records including
verified empty lists, and verify their server-written version and time. A partial write failure
names written lanes and saves no baseline. Explicit releases associate exact pre-baseline order
IDs with the lane, worker session and evidence; they neither complete a ticket nor suppress later
orders. Known conflicts and scoped ticketless orders SHALL be refused.

The persisted baseline binds an immutable server epoch, scope identity, coordinator and worker
session IDs, plan versions and evidence hash. Checks SHALL require a complete post-epoch order
window and complete known-coordinator SET/append/remove/reorder transition history. A move,
foreign writer, missing history, scope or identity change, or retention lower bound beyond the
epoch invalidates that authority. Checks and Stop bootstrap SHALL NOT adopt or renew an epoch,
clear notification budgets or infer old-ticket completion. An earlier retention gap remains
observable without invalidating a complete new current-authority baseline.

Continuous idle is the run of fresh IDLE observations sharing the same native session and
known turn-close identity, not the newest relay event's age. A gap
longer than twice the five-minute check interval, a missing observation, WAITING or UNKNOWN
breaks that sampled run. Sparse checks MAY use a fresh authoritative idle-age proof covering the
native close and latest owned child, tool and build activity. An old main close alone is not proof
when owned work recently finished or its history is unavailable. A program change cannot reset
the coordinator-wide prompt budget.

The hook uses only a report at most 120 seconds old and the verified coordinator session/pane
binding captured by the collector. It suppresses subagent and already-continuing Stop invocations.
It claims one bounded aggregate reminder atomically before printing it. Condition identity uses
normalized scope, lane, condition kind and ticket, excluding reason, timestamp and session. Both
per-condition and coordinator-wide cooldowns are 15 minutes. Each condition receives at most
three reminders; reaching the budget creates one persistent visible escalation and suppresses
further automatic prompts. Source faults never produce an idle push. All faults for one scoped lane form one condition,
and each other source keeps its own. A source fault other than the ownership baseline is reported
once and then stays open in check without further prompts. Conditions for lanes that left the
scope are dropped. Observation mode never claims reminders. State failures allow Stop and
emit a diagnostic. Retry is an explicit operator command; acknowledgements are not recovery.

A lane under an operator pause ([ix-relay FR-076](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-076-operator-lane-pause.md)) that is in force at relay time is parked. A parked lane is classed `PAUSED`, even when it has no registration or fleet row. It gets no finding and no source fault, and its conditions stay stored, unreported and with their reminder counts, until the pause ends. It is left out of completeness and of the WAITING test. The report lists it under `parked` with lane, end time, reason and writer. Its queue and order reservations stay as they are, and unknown order ownership on it still withholds ready work. A pause does not change the scope revision.

When a lane has an assigned ticket and its current relay lane focus record names another target, the lane carries a `focus_check` line naming both, and an assigned-idle finding for the lane adds that line to its action. The check adds no finding, fault or prompt of its own.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-054-AC-1 | Check emits a versioned typed CLEAR, ACTION_REQUIRED, WAITING, NO_READY_WORK or UNKNOWN report. Incomplete inputs never return CLEAR or NO_READY_WORK; settled exits 0 and ACTION_REQUIRED/UNKNOWN exits 1. | Test |
| FR-054-AC-2 | Live collection reads scoped fleet facts, assignments and bounded complete workspace/PR/branch inventory without fleet ledger/assignment/action writes. Missing configured lanes or ambiguous coordinator binding is UNKNOWN. | Test |
| FR-054-AC-3 | An idle finding becomes overdue after ten minutes of contiguous IDLE samples sharing a known native turn-close identity, with no gap over ten minutes; changed turns, WAITING, WORKING, UNKNOWN, missing/stale or reversed-clock samples break the idle run. Owned queued/running builds and child workers retain the fleet classifier's WAITING/WORKING result. | Test |
| FR-054-AC-4 | Empty complete scoped unowned-ready inventory suppresses only idle empty staffing; it does not suppress assigned idle work, stale orders or source faults. Failed/partial queries remain UNKNOWN. | Test |
| FR-054-AC-5 | Atomic reminder claims survive concurrent processes and restarts; normalized stable conditions exclude volatile reasons/time/session. Per-condition and coordinator-wide 15-minute cooldowns apply, including across scope changes. One prompt aggregates eligible findings. | Test |
| FR-054-AC-6 | Three reminders create one persistent open escalation for that condition. A source fault other than `ownership_baseline` escalates after one reminder, its line says it is reported once and stays open in check, and a prompt holding only source faults asks to route each once without pushing work. Missing/stale/changed reasons and acknowledgements do not reset it. Fresh expected-ticket work, explicit fresh scoped terminal disposition or operator retry ends suppression; conditions still idle retain their reminder count. Positive terminal evidence is independent of unrelated readiness-source failures. | Test |
| FR-054-AC-7 | Cached hook mode performs no remote read. Refresh mode rejects non-Stop/subagent/continuation, observation-mode and mismatched native callers before remote work; a stale last-verified exact hint may authorize refresh but only a new fresh same-caller binding authorizes a claim. Failed checks retain the hint without retaining claim authority. Errors allow stopping. | Test |
| FR-054-AC-8 | Check source refresh and hook input/output/state lock waits are bounded. A timed-out check publishes UNKNOWN and cannot leave fresh actionable cache. Unknown fields at owned config/persistence boundaries are refused; additive Claude common input fields are accepted. | Test |
| FR-054-AC-9 | Plugin documentation supplies opt-in bounded-refresh Stop configuration, preserves the program's configured cadence including a 30-minute check-in, creates no duplicate job, distinguishes heartbeat supervision from Stop enforcement, and explains observe/enforce, cooldown, no-work, escalation and retry. Existing relay hooks are preserved. | Inspection |
| FR-054-AC-10 | Default 30-second collection overlaps independent scoped inventory and lane evidence, batches GitHub branches at 100 records per page with at most four repository readers, and retains explicit unknown coverage on relevant failures. Timings identify slow stages. Closed irrelevant ticket attachments and unrelated lane defects do not suppress scoped actions; expired receipt flags without an attributable scoped obligation cannot request work retry. Native idle age rejects recent owned-child/build activity and missing history. | Test |
| FR-054-AC-11 | Explicit coordinator adoption validates a bounded complete current roster against one fresh status reply per lane and genuine worker sessions, reconciles version-checked FR-072 SET records including explicit empty lists, and persists one immutable scope/session-bound epoch only after complete readback. Missing/null plan versions, conflicts, scoped ticketless orders and partial writes refuse a baseline. Exact evidenced pre-epoch releases never imply completion or suppress later orders. Complete post-epoch order and known-coordinator transition coverage remains required; retention, scope, identity or history changes invalidate authority without resetting notification budgets or auto-renewing the epoch. The roster names 1..16 unique `status_request_ids`; the single `status_request_id` field is refused. For each lane the freshest reply from its current session agent to a coordinator-created request is used; request and reply are each at most 45 minutes old and the reply follows its request. Requests by anyone else, stale or early replies and replies from an earlier session of the lane supply nothing. Adoption reads the roster's requests plus the program's recorded ones. The read-only draft reads requests given with `--status-request` for that run only, plus recorded ones when the coordinator store already exists; it records nothing and never creates the store. The draft lists the reply used per lane and the lanes still missing. | Test |
| FR-054-AC-12 | A missing or mismatched cached hint permits at most one bounded genuine leased-directory lookup. Only the exact configured coordinator/native session/pane match authorizes a full refresh within the remaining deadline; a fresh same-caller post-refresh binding remains mandatory for a claim. Wrong, unavailable, ambiguous, inherited or focused-pane associations cannot authorize that refresh. Non-main/continuation/observation-mode inputs skip the lookup; bootstrap neither adopts ownership nor resets budgets. | Test |
| FR-054-AC-13 | Every fault keyed `<source>:<lane>` for a scoped lane, matched ignoring case, forms one source-fault condition for that lane with one reminder budget; its action names each source and reason. Other sources remain one condition each. Legacy per-source conditions for a scoped lane are deleted. A lane-class investigation keeps the more specific fleet or unavailability reason. Stored conditions for a lane address outside the current scoped lanes are deleted on observation. | Test |
| FR-054-AC-14 | An order with no recorded consumption is settled, as if acted, by later evidence from its recipient lane's current verified session: a structured status reply submitted by that session's relay agent after the order's enqueue time to a status request created after that time, or a hook event of that session after the enqueue time whose worktree names the order's expected ticket. Status replies are read only for recorded requests: those given to `coordinator check --status-request ID` or sent by `coordinator adopt --request-status`. Each is recorded with its relay creation time and ordered by it; an ID the relay does not know is refused, and recording an ID again changes nothing. The newest eight per program are kept. A settled order adds no `unread_order` entry and no stale-order flag, keeps its expected-ticket reservation, and is listed on the lane, newest evidence first and at most twenty with a count of the omitted rest, as `order <id> superseded by status reply <request> at <ms>` or `order <id> superseded by work on <ticket> at <ms>`. A reply to a request created at or before the order, evidence from before the order and evidence from another session settle nothing, and an order without such evidence keeps its unread and stale-order behavior. | Test |
| FR-054-AC-15 | `coordinator adopt --request-status` runs only in the configured coordinator's genuine native session. It creates one status request from that session for every scoped lane with a genuine current binding, or with `--missing-only` only for lanes without a usable reply among recorded requests, records the request for the program with its relay creation time, queues one reply notice per asked lane and reports its ID, the lanes asked, notices not queued and unbound lanes. When no lane is missing it creates no request. | Test |
| FR-054-AC-16 | A scoped lane with an operator pause in force at relay time is `PAUSED` whatever its fleet evidence, including no registration. It gets no finding and no source fault, its own fleet defects and the host defects of a host whose scoped lanes are all paused are dropped, and stored conditions for it are neither reported nor deleted and keep their reminder counts. It is left out of `complete` and of WAITING, and it is listed under the report's `parked` field with lane, `until_ms`, reason and writer. Unknown order ownership on a paused lane still clears ready candidates and leaves the inventory incomplete. The report's scope revision is the same with and without the pause. | Test |
| FR-054-AC-17 | When a lane's relay lane focus record names a target other than the lane's first remaining assigned ticket, the lane's `focus_check` names both, and an assigned-idle finding for the lane ends its action with that text. A focus on the assigned ticket, ignoring case, no focus record, or no assigned ticket gives no `focus_check`. The check adds no finding, fault, prompt or change of result. | Test |
| FR-054-AC-18 | The adoption revision stored in adoption baselines is a hash of the lower-case program name, the lower-case coordinator address and the set of lower-case worker lane addresses. Editing projects, repositories, initiatives, lane `owns` text, lane slots, the plan, other roles or comments leaves it unchanged; adding, removing or renaming a lane, or changing the coordinator, changes it. | Test |
| FR-054-AC-19 | The guard resolves `--program` through `[programs.<P>]` (case-insensitive, unique): it takes `scope` and `enforce` from the entry and `coordinator` from the scope file, and `[coordinator]` accepts only `state_path`. A configuration with `[coordinator.programs]`, or a registry entry with `coordinator`, is refused with an error naming the new place; a scope file without `coordinator` is refused with an error naming that field. | Test |
| FR-054-AC-20 | The membership revision is a hash of the lower-case `linear_team`, the set of lower-case project names and the set of lower-case repository names; editing lanes, roles, `owns`, slots, the plan or comments leaves it unchanged. A cached report and the idle continuity of its lanes are keyed by both revisions: after a project, repository or `linear_team` edit the Stop hook does not claim from the earlier report, and an idle lane starts a new idle run, while the adoption baseline stays valid. | Test |

## Operational Limits

The scheduled check is required: Stop cannot wake an already idle coordinator and does not run
on user interruption or API failures. Existing shared monitoring owns missing-checker and dead
session alerting. Check records an observation heartbeat; no private background loop is created.
Prompt text requests a bounded next action and subsequent check. Sending, delivery and acknowledgement
alone never prove that a worker took up its ticket. Fresh WORKING/WAITING on the assigned ticket
or verified completion/disposition is recovery. UNKNOWN breaks idle measurement but never erases
an open escalation. An unchanged no-ready-work observation may expire and be recomputed without
creating repeated staffing prompts or owner requests.

## Dependencies

- [FR-019](FR-019-program-scope-check.md): the program registry and the scope file.
- [FR-001](FR-001-ready-queue.md): structured readiness and queue ordering.
- [FR-034](FR-034-fleet-lane-status.md): shared lane classification and owned-work evidence.
- [FR-037](FR-037-fleet-focus-and-drift.md): shared hook-derived ticket focus for uptake verification.
- [ix-relay FR-072](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-072-ordered-lane-assignment-list.md): versioned current assignment records.
- [ix-relay FR-076](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-076-operator-lane-pause.md): operator lane pauses read at relay time.
- [ix-relay FR-057](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-057-lane-focus-is-explicit-and-visible.md): the typed lane focus record of the current session.
