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

`coordinator check --program NAME --json` SHALL observe the program's scope lanes,
assignments and scoped readiness without committing fleet ticks, consuming escalation rungs,
completing assignments or sending messages. It MAY persist its own observations and cached report.
`coordinator hook --program NAME` SHALL adapt that cache to Claude's Stop protocol. Its explicit
`--refresh` mode SHALL validate the main coordinator's exact native session/pane hint before a
bounded refresh, then require a new fresh binding for the same caller before any reminder claim.
When that hint is absent or mismatched, refresh mode MAY perform one bounded leased-directory
lookup of the configured coordinator's genuine native session and pane. Only an exact current
caller match authorizes the full supervised refresh; it never authorizes a reminder claim.
Non-Stop, subagent and observation-mode inputs SHALL skip that lookup. Continuations in reminder-only mode SHALL also skip it, subject to FR-054-AC-25. The directory
preflight and full refresh share the configured deadline. No inherited, focused or guessed pane
association is accepted. The last verified hint survives failed checks but never authorizes a claim. Installation SHALL
default to observation mode and preserve existing hooks and the configured check-in cadence.
`coordinator retry --program NAME --condition ID` is the explicit operator retry of one
escalated condition.

The guard reads its program from the program registry of [FR-019](FR-019-program-scope-check.md):
the program document in the relay names `enforce` and the
coordinator's three-part relay address, and `[coordinator]` holds only the persistent state path.
The guard SHALL refuse a configuration that still has `[coordinator.programs]` with an error
that programs live in the relay. The document's `lanes` is the only roster: the guard evaluates
exactly those lanes. Lane ownership of tickets comes only from the explicit ticket references of
each lane scope ([FR-055](FR-055-one-scope.md)), read through relay-core. `check` and `retry` take
`--program`; without it the program is the one whose Herdr workspace is the caller's (FR-055).

The guard revision SHALL hash the program name, the coordinator and the set of worker lane
addresses. The guard SHALL also compute a membership revision of the program's Linear team, scope references,
projects and repositories, which the check reads. A cached report and its idle runs SHALL be
valid only for the guard revision and the membership revision they were observed with, so editing
either resets them. The scope's explicit projects and lanes fence the check. Missing or
ambiguous scope, identity or source coverage SHALL remain UNKNOWN, except for the contained source
faults of FR-054-AC-24, which report WAITING with incomplete evidence.

The live collector reads lanes through the one fleet engine
([FR-034](./FR-034-fleet-lane-status.md) `status_report`), with the program's scope lanes, and
reuses its bounded workspace snapshot and the ready queue. A ready candidate already assigned,
started, attached to an open PR or represented by a live branch is not unowned work.
The collector lists the open pull requests of each scope repository, then searches its branches
only for the identifiers of ready candidates that no assignment, state or pull request claims; it
never lists every branch of a repository. The search is GitHub's filtered ref query, which matches
a case-insensitive substring of the branch name; the collector then applies the whole-identifier
rule to the returned names. Absence is established only when the matches were not cut off.
An inventory read failure produces a source finding with the underlying reason. Pull request and
branch coverage are separate sources, `github.pulls:<owner>/<name>` and
`github.branches:<owner>/<name>`: either leaves ready candidates unverified, and no lane,
assignment or other repository.
NO_READY_WORK requires complete scope, lane, assignment, blocker, PR and branch inventory; it is
scoped absence of unowned ready work, never permission to widen scope.

The coordinator store and report have schema version 4 and the store holds only cached state. A store of any other
version is discarded on open: its report, condition, binding-hint and prompt-budget tables are
dropped and rebuilt empty. Nothing is converted.

Continuous idle is the run of fresh IDLE observations sharing the same native session and
known turn-close identity, not the newest relay event's age. The idle proof comes from the
engine row (FR-034-AC-48). A gap longer than twice the five-minute check interval, a missing
observation, WAITING or UNKNOWN breaks that sampled run. Sparse checks MAY use a fresh
authoritative idle-age proof covering the native close and latest owned child, tool and build
activity. An old main close alone is not proof when owned work recently finished or its history
is unavailable. A program change cannot reset the coordinator-wide prompt budget.

The hook uses only a report at most 120 seconds old and the verified coordinator session/pane
binding captured by the collector. It suppresses subagent and already-continuing Stop invocations.
It claims one bounded aggregate reminder atomically before printing it. Condition identity uses
normalized scope, lane, condition kind and ticket, excluding reason, timestamp and session. Both
per-condition and coordinator-wide cooldowns are 15 minutes. Each condition receives at most
three reminders; reaching the budget creates one persistent visible escalation and suppresses
further automatic prompts. Source faults never produce an idle push. All faults for one scoped lane form one condition,
and each other source keeps its own. A source fault is reported once and then stays open in check
without further prompts. Conditions for lanes that left the scope are dropped. Observation mode
never claims reminders. State failures allow Stop and emit a diagnostic. Retry is an explicit
operator command; acknowledgements are not recovery.

A lane under an operator pause ([ix-relay FR-076](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-076-operator-lane-pause.md)) that is in force at relay time is parked. A parked lane is classed `PAUSED`, even when it has no registration or fleet row. It gets no finding and no source fault, and its conditions stay stored, unreported and with their reminder counts, until the pause ends. It is left out of completeness and of the WAITING test. The report lists it under `parked` with lane, end time, reason and writer. Its assignment list stays as it is. A pause does not change the scope revision.

When a lane's observed ticket is outside its lane scope, the lane carries an `out_of_scope` line naming both, and an assigned-idle finding for the lane adds that line to its action (FR-055).

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-054-AC-1 | Check emits a versioned typed CLEAR, ACTION_REQUIRED, WAITING, NO_READY_WORK or UNKNOWN report. Incomplete inputs never return CLEAR or NO_READY_WORK; settled exits 0 and ACTION_REQUIRED/UNKNOWN exits 1. | Test |
| FR-054-AC-2 | Live collection reads the program's scope lanes through the fleet engine, assignments and bounded workspace, open-PR and ready-candidate branch inventory without fleet ledger/assignment/action writes. A source failure for an observed scope lane stays attributed to that lane. Missing configured lanes or ambiguous coordinator binding is UNKNOWN. | Test |
| FR-054-AC-3 | An idle finding becomes overdue after ten minutes of contiguous IDLE samples sharing a known native turn-close identity, with no gap over ten minutes; changed turns, WAITING, WORKING, UNKNOWN, missing/stale or reversed-clock samples break the idle run. Owned queued/running builds and child workers retain the fleet engine's WAITING/WORKING result. | Test |
| FR-054-AC-4 | Empty complete scoped unowned-ready inventory suppresses only idle empty staffing; it does not suppress assigned idle work or source faults. For legacy reports, failed/partial queries remain UNKNOWN, except for the contained source faults of FR-054-AC-24. | Test |
| FR-054-AC-5 | Atomic reminder claims survive concurrent processes and restarts; normalized stable conditions exclude volatile reasons/time/session. Per-condition and coordinator-wide 15-minute cooldowns apply, including across scope changes. One prompt aggregates eligible findings. | Test |
| FR-054-AC-6 | Three reminders create one persistent open escalation for that condition. A source fault escalates after one reminder, its line says it is reported once and stays open in check, and a prompt holding only source faults asks to route each once without pushing work. Missing/stale/changed reasons and acknowledgements do not reset it. Fresh assigned-ticket work, explicit fresh scoped terminal disposition or operator retry ends suppression; conditions still idle retain their reminder count. Positive terminal evidence is independent of unrelated readiness-source failures. | Test |
| FR-054-AC-7 | Cached hook mode performs no remote read other than its program document, which is read within the hook's `--timeout` and leaves the refresh only the rest of that deadline. The reminder path skips non-Stop, subagent, continuation, observation-mode and mismatched native callers before refresh; a stale last-verified exact hint may authorize refresh but only a new fresh same-caller binding authorizes a claim. Failed checks retain the hint without retaining claim authority. Errors allow stopping in reminder mode. The completion check follows FR-054-AC-25. | Test |
| FR-054-AC-8 | Check source refresh and hook input/output/state lock waits are bounded. A timed-out check publishes UNKNOWN and cannot leave fresh actionable cache. Unknown fields at owned config/persistence boundaries are refused; additive Claude common input fields are accepted. A coordinator store whose version is not 2 is refused with a message that says to delete the state database. | Test |
| FR-054-AC-9 | Plugin documentation supplies opt-in bounded-refresh Stop configuration, preserves the program's configured cadence including a 30-minute check-in, creates no duplicate job, distinguishes heartbeat supervision from Stop enforcement, and explains observe/enforce, cooldown, no-work, escalation and retry. Existing relay hooks are preserved. | Inspection |
| FR-054-AC-10 | Default 30-second collection overlaps independent scoped inventory and lane evidence, reads pull requests and branches with at most four repository readers each, and retains explicit unknown coverage on relevant failures. Timings identify slow stages. Closed irrelevant ticket attachments and unrelated lane defects do not suppress scoped actions. The idle proof comes from the engine row and rejects recent owned-child/build activity and missing history. | Test |
| FR-054-AC-11 | The coordinator's genuine native identity is read from the relay (`agent-msg whoami`) and matched to its verified relay registration by session and pane; an alias, a stale registration or another session's registration is not the coordinator. | Test |
| FR-054-AC-12 | A missing or mismatched cached hint permits at most one bounded genuine leased-directory lookup. Only the exact configured coordinator/native session/pane match authorizes a full refresh within the remaining deadline; a fresh same-caller post-refresh binding remains mandatory for a claim. Wrong, unavailable, ambiguous, inherited or focused-pane associations cannot authorize that refresh. Non-main and observation-mode inputs skip the lookup. Continuations that use the completion check follow FR-054-AC-25. Bootstrap never resets budgets. | Test |
| FR-054-AC-13 | Every fault keyed `<source>:<lane>` for a scoped lane, matched ignoring case, forms one source-fault condition for that lane with one reminder budget; its action names each source and reason. Other sources remain one condition each. A lane-class investigation keeps the more specific fleet or unavailability reason. Stored conditions for a lane address outside the current scoped lanes are deleted on observation. | Test |
| FR-054-AC-14 | Lane scopes are read through relay-core with the session-independent lane address, so a lane's reserved tickets are its explicit ticket references. | Test |
| FR-054-AC-16 | A scoped lane with an operator pause in force at relay time is `PAUSED` whatever its fleet evidence, including no registration. It gets no finding and no source fault, its own fleet defects and the host defects of a host whose scoped lanes are all paused are dropped, and stored conditions for it are neither reported nor deleted and keep their reminder counts. It is left out of `complete` and of WAITING, and it is listed under the report's `parked` field with lane, `until_ms`, reason and writer. The report's scope revision is the same with and without the pause. | Test |
| FR-054-AC-17 | When a lane's observed ticket is outside its lane scope, the lane's `out_of_scope` line names both, and an assigned-idle finding for the lane ends its action with that line. | Test |
| FR-054-AC-18 | The guard revision is a hash of the lower-case program name, the lower-case coordinator address and the set of lower-case worker lane addresses. Editing projects, repositories, initiatives, lane `owns` text, lane slots, the plan, other roles or comments leaves it unchanged; adding, removing or renaming a lane, or changing the coordinator, changes it. | Test |
| FR-054-AC-19 | The guard resolves `--program` to its program document in the relay by its exact name, case included: it takes `enforce` and `coordinator` from the document, and `[coordinator]` accepts only `state_path`. A configuration with `[coordinator.programs]` or `[programs.<P>]` is refused, saying programs live in the relay; a program document without `coordinator` is refused with an error naming that field. | Test |
| FR-054-AC-20 | The membership revision is a hash of the lower-case `linear_team`, the set of lower-case project names and the set of lower-case repository names; editing lanes, roles, `owns`, slots, the plan or comments leaves it unchanged. A cached report and the idle continuity of its lanes are keyed by both revisions: after a project, repository or `linear_team` edit the Stop hook does not claim from the earlier report, and an idle lane starts a new idle run. | Test |
| FR-054-AC-21 | A coordinator store of another schema version (an earlier build's cached report with retired field names) is discarded on open and rebuilt empty; refresh then succeeds without a decode error. | Test |
| FR-054-AC-22 | The guard shares fleet tick delivery eligibility (FR-038-AC-30). It prompts only the first actionable assignment in lane order, including existing started duties. Open blocked assignments reserve the lane even when other work is available. Only authorized new coding starts enter the unowned ready pool. Cached reports without fresh eligibility evidence cannot prompt staffing or continuation. | Test |
| FR-054-AC-23 | `ready_queue` programs keep the rules above. In `blocks` and `chunks` mode: an idle lane with nothing assigned raises `NeedsAssignment` whatever the ready queue holds; it is suppressed only when ownership is unknown (`ownership_unknown`) or by the idle threshold; its action names `ix-board fleet assign --block <slug>` (blocks) or the next plan chunk (chunks) and lists no ready candidates; delivery applies no ready-count or ready-actionable gate to it; it recovers when the lane works, waits or holds a non-empty scope, and stays open while the lane is idle and unassigned; NO_READY_WORK is never reported. | Test |
| FR-054-AC-24 | In legacy reports, a lane is judged on its own fleet row and its own faults: a defect on another lane or host leaves its findings eligible, the report and inventory carry `evidence_complete` in place of `complete`, and the result is UNKNOWN only when a lane that is not parked lacks evidence and nothing is actionable. Two kinds of source fault are contained: a GitHub ownership fault (FR-054-AC-27), which bears only on unowned ready work, and a failed or slow continuation read of one working or waiting lane (`annotation:<lane>`), which leaves that one lane unverified and names the refusal. With every lane that is not parked working or waiting, scope membership read and no other fault, these report WAITING with incomplete evidence, and the Stop gate holds on the incomplete evidence. | Test |
| FR-054-AC-25 | An enforced hook with `--refresh --require-complete` checks every main Stop, including continuations. An explicitly scoped `--program P --refresh` hook also uses that completion check on main Stop continuations. After verifying the native coordinator identity, it blocks on unknown or unavailable evidence and on open assigned work unless fresh evidence records a blocker or an active operator pause with a reason. Allowing Stop requires a current refresh. Reminder cooldown and escalation limit notifications without clearing the completion gate. | Test |
| FR-054-AC-26 | The scoped coordinator Stop computes staffing and outstanding coordinator actions from fresh program evidence independently of declarations and reminder eligibility. Ready work without a verified working lane, unresolved coordinator action, and unknown evidence refuse Stop. A ticket-wise halt declaration still requires matching current completion, blocker, live work and wake, or acted handoff evidence. Each declaration event and the final decision retain bounded typed source facts for wake and handoff checks, with `cannot_decide` distinct from a verified refusal; both continue to refuse Stop. | Test |
| FR-054-AC-27 | Branch ownership is read by searching each scope repository for the identifiers of unclaimed ready candidates, so the requests do not grow with the branches a repository holds. Each repository request has its own time limit, and the pull request listing, the branch search and the later reads each keep part of the source window, so a repository that hangs costs only itself. A repository that fails or times out is named in a `github.pulls:<owner>/<name>` or `github.branches:<owner>/<name>` source finding and leaves no lane unverified; workspace scope membership is still checked, and lanes that are all working or waiting report WAITING with incomplete evidence. A candidate is never ready while a repository is unread or its branch search is cut off without an exact match. A candidate that only a branch or an undetermined pull request ties to an owner is named in a `github.ownership:<ticket>` source finding and is treated as an unread repository is. A lane whose continuation cannot be established names the missing prerequisite. | Test |
| FR-054-AC-28 | Board persists the M07 coordinator pass, original operation, revision, obligations and wait lineage together. The M07 transition and guard tables govern creation, progress, wait, rebind, reconciliation and settlement. Only a recovered current Working pass can propose assignments. A report cannot open or settle a pass. | Test |
| FR-054-AC-29 | For a governed program the M08 partition supersedes the legacy fault predicates of AC-4 and AC-24. Missing global roster or scope evidence yields UNKNOWN. A local gap alone leaves WAITING when scope is usable and nothing is actionable. Incomplete evidence always holds Stop. Each M08 run closes one bounded evidence cut. Apply the M08 verdict partition to that cut only, preserving evidence gaps and independent due work. A late source or collector failure cannot replace the sealed cut. | Test |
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

- [FR-019](FR-019-program-scope-check.md): the program document in the relay.
- [FR-001](FR-001-ready-queue.md): structured readiness and queue ordering.
- [FR-034](FR-034-fleet-lane-status.md): shared lane classification and owned-work evidence.
- [FR-037](FR-037-fleet-observed-ticket-and-drift.md): shared hook-derived ticket scope for uptake verification.
- [ix-relay FR-072](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-072-ordered-lane-assignment-list.md): versioned current assignment records.
- [ix-relay FR-076](https://github.com/agent-ix/ix-relay/blob/main/spec/functional/FR-076-operator-lane-pause.md): operator lane pauses read at relay time.
- ix-relay lane scopes (SWM-797): the lane scope of each lane.
