---
id: FR-076
title: Land a group on the main it was tested on, and make the moves that are due without an agent
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-049"
    type: depends_on
provenance:
  source: SWM-1023, SWM-1024
---
# FR-076: Land a group on the main it was tested on, and make the moves that are due without an agent

## Description

A landing group is tested once on the current main branch and then lands, or a member that failed is ejected and the group is tested again. Every move of that cycle is an operation of the group's lifecycle ([FR-075](./FR-075-stored-plan.md)). ix-board defines no state, operation, rule or limit: the packs declare them.

A pack's `operations` object names, for an operation:

| Field | Meaning |
|-------|---------|
| `sets` | The yes-or-no facts the operation sets or clears. Every other fact stays as it was. |
| `when_broken` | Rules that make the operation due when any is broken. |
| `when` | Facts that make the operation due when all have these values, as the sources read them. |
| `records_base` | The operation records the head of the repository's main branch as the base of a landing group. |
| `members_make` | The operation the members of a landing group make together with this one. |
| `records_head` | The operation records the head commit of every pull request of a batch's tickets; the facts it `sets` as true then hold only while those pull requests are still at that head. |

A pack's `formation` object names the state a member must be in and a name prefix, and lets the controller form that pack's container from members that are in none: the batch pack from changes, the landing group pack from batches.

An operation with neither `when_broken` nor `when` needs judgement and is never made by the controller.

## Behavior

### Facts and guards

The plan records a landing group's `facts` and its `base`. A move of a declared operation sets the facts it names. A fact that no operation has set is false.

`base_is_main` is never stored. It is true when the group's `base` is the head of the repository's main branch now, false when the group has no base, and missing when the main branch cannot be read. A group that lands after main took another merge therefore breaks the rule that a landed group was tested on main, and one whose main cannot be read cannot be told.

For a move that names a guard, and an operation the pack declares, ix-board runs the guard on the facts as they are after the move: the recorded facts, `base_is_main`, `members`, `observed_at`, `first_member_at` and `taking_members`. For a change or batch the controller runs it on the facts the sources gave and on what the operation sets. A change moved by hand with an operation the pack declares has its guard run the same way, on the facts the plan gives of the ticket (FR-075), what the operation sets and, when the guard reads more, the facts the sources give; a source that cannot be read leaves its facts out and the guard cannot be told. A broken guard, and one that cannot be told, refuse the move and write nothing. A guard that holds is not reported unchecked. A move of an operation the pack does not declare behaves as FR-075 says and is reported with its guard not checked.

A batch stores its `facts` and, when an operation with `records_head` is made, such as its test passing, the head of every pull request of its tickets. A fact that operation sets as true is true only while every one of those pull requests is at its recorded head, compared with the head GitHub gives now; it is false for a batch that recorded none and missing when the heads cannot be read. A push therefore keeps a batch out of a landing group until its test passes again. The review and finding facts of a batch are those its tickets' sources give, true when true of every pull request.

An operation with `records_base` reads the head of the main branch and records it; when it cannot be read the move is refused. When a landing group makes an operation with `members_make`, each of its batches makes the operation named there.

### The controller

`plan controller` makes the moves that are due, in this order, each from facts read at the code host and the tracker as `flow check` reads them, and from the plan:

For tracker workspace facts, the controller is an observer of the shared Linear cache: it reads a cached snapshot and never refreshes that snapshot itself. The snapshot must be present, not future-dated, and within the configured cache lifetime. When it is absent or fails those freshness checks, dependent tracker facts are unavailable and the controller leaves any move that requires them unmade for that run, even when the stale snapshot contains facts that would make the move due. Other required Linear reads, including review-record searches for observed pull requests, may still run; the request ledger labels them `plan.controller` for direct runs or `plan.controller<job-id>` for cadence children, and records the program and lane when available. FR-049 limits cadence job IDs to 145 safe caller-label bytes, keeping the full cadence label within the ledger's 160-byte limit.

1. Forms a batch, in each repository, of the changes that are in no batch and are in the state the batch pack's `formation` names, as many as its limits allow, in plan order.
2. Forms a landing group, in each repository, of the batches that are in no group and are in the state the landing pack's `formation` names: it adds them to the group that still takes members, else to a new one, as the group's limits allow.
3. On every landing group that is not final and not waiting, makes the operation declared from its state that is due. An operation with `records_base` is a test asked for: the group is closed on the main head it records, and the run reports that head and the group's batches as a request.
4. On every change that is not final and not waiting, first closes its ticket in the tracker when the facts the change pack names under `closes_ticket` hold (for example the change is merged and its ticket is open) and a pull request of the ticket says it closes it (`Closes`, `Fixes` or `Resolves` before the identifier in the same sentence, not negated; `Refs` does not), then makes in turn the operations declared from its state that are due on the facts of its sources. The facts `closes_ticket` declares false read as true after the close, so a move that waits for the ticket being closed, such as `close`, is due in the same run. A ticket that cannot be closed is listed as not made and tried again.
5. For every landing group that is in a state an operation with `records_base` leads to, lists its test on the recorded main head on every run until the result is recorded. When that operation declares `asks`, a command, the controller runs it once for each recorded base and notes the build it submitted; a command that fails is listed as not made and tried again.

A due move that is refused, and one whose facts cannot be read, are listed as not made with the reason and change nothing. A run that makes no move writes nothing and leaves the program's revision as it was.

### The caller

A cadence job of kind `plan_controller` ([FR-049](./FR-049-cadence.md)) runs `plan controller` at its interval. Its command begins with `plan` and names `controller`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-076-AC-1 | A declared operation sets exactly the facts the pack names, and the plan stores them; a pack that declares nothing for an operation leaves its guard unchecked as in FR-075. | Test |
| FR-076-AC-2 | A guard is run on the facts after the move; a broken guard and one that cannot be told refuse the move and write nothing, and a guard that holds is not reported unchecked. | Test |
| FR-076-AC-3 | The controller makes the operation whose `when_broken` rule is broken or whose `when` facts hold, and no other, and leaves a waiting group alone. | Test |
| FR-076-AC-4 | A move the controller makes on a change runs its guard on the facts of its sources and what the operation sets. | Test |
| FR-076-AC-5 | A group does not land on a main that moved after its base was recorded, and a main that cannot be read refuses the move that records it and leaves the guard of a landing untold. | Test |
| FR-076-AC-6 | The controller forms a landing group of batches that wait to land, closes a group when it is due, and reports the main head and batches of the test it asks for; a close whose main cannot be read is listed as not made. | Test |
| FR-076-AC-7 | The controller forms a batch of the ready changes of a repository within the pack's limits and puts no change in two batches. | Test |
| FR-076-AC-8 | The controller makes the moves of a change that its sources say are due, and lists a change whose facts it cannot read. | Test |
| FR-076-AC-9 | A controller run that makes no move is reported without a write. | Test |
| FR-076-AC-10 | When a landing group makes an operation with `members_make`, its batches make the operation named. | Test |
| FR-076-AC-11 | A cadence job of kind `plan_controller` runs a `plan` command that names `controller`, and no other. | Test |
| FR-076-AC-12 | A batch joins a landing group only while every pull request of its tickets is at the head recorded when its test passed: the operation that records heads stores the batch's facts and those heads, and a fact it sets is true only while GitHub's heads are the same. A push, or heads that cannot be read, keep the batch out and list it as not made. | Test |
| FR-076-AC-13 | A refused join leaves no new empty group, and a group or batch the controller forms takes the first free name, so a batch whose first group ended gets another. | Test |
| FR-076-AC-14 | A ticket with several pull requests has a fact only when all of them give the same value, so one part merged and another open makes the ticket neither merged nor open. | Test |
| FR-076-AC-15 | A change whose pull requests are merged but whose ticket is still open and whose pack does not close it is not closed in the plan and is listed as waiting for the ticket. | Test |
| FR-076-AC-16 | The test a controller run asks for is printed in the text output, and asked for again on every run until the group leaves the state that waits for it. | Test |
| FR-076-AC-17 | The controller closes the ticket of a change in the tracker when the facts the pack names for it hold and its pull request says it closes the ticket (`Closes TICKET`; `Refs TICKET` does not), once, records in the history, once for the ticket and not again on later runs, whether it closed the ticket or found the tracker had closed it already (read fresh when it closes), takes whether the ticket is closed from the pull requests that say they close it (another pull request that also names other tickets does not decide it), and makes in the same run the move that waits for the ticket to be closed; a ticket that cannot be closed is listed and tried again. | Test |
| FR-076-AC-18 | The controller submits the build a landing group waits for by running the command its pack declares, once for each recorded main head, prints the build it submitted, and lists a command that failed and tries it again on the next run. | Test |
| FR-076-AC-19 | A batch moved by hand runs its guard on the facts its members' sources give and the facts the plan records, and is refused when the guard is broken or cannot be told; a move that its landing group makes on its batches (`members_make`) is refused on a batch while a landing group holds it (once the group has ended, the batch may make the move itself). | Test |
| FR-076-AC-20 | The recorded sequences of plan commands under `tests/fixtures/plan-cases` replay against the fixture packs with the outcomes they record: refused and made moves of a change, a batch and a landing group (including a batch's move made by its group), the batches the controller forms of the ready changes of each repository (which changes each holds, within the pack's limits, none in two), undeclared moves, a write at an old revision, the `ticket_ready` and `assigned` facts the plan gives, and the changes that have ended (those that get no planned bar). | Test |
| FR-076-AC-21 | `plan landing test <group>` merges the pull requests of the group's batches onto the main head the group recorded, in a scratch checkout, runs the gate there, and records the result as the group's pass or fail move, exiting 1 after it records a failure so the build that ran it does not show success; a pull request that does not merge fails the test and is named. | Test |
| FR-076-AC-22 | A landing group whose submitted build the pack declares a `reads` command for has that command run on every controller run while the group waits for its result; a build whose first line starts with `failed` is reported as `TEST BUILD FAILED` (and under `requests` in JSON) on every run and is not submitted again, a build that has not failed is not reported, a build that cannot be read back is listed as not made, and a pack that declares `reads` for an operation that declares no `asks` is refused when it is loaded. `ix-board plan build-state <request>` prints a build's state from `ix-build status`, `failed` first when it ended without passing. | Test |
| FR-076-AC-23 | A change that is in no final state, whose pull requests have merged (the facts the pack's `closes_ticket` names as true hold), and from whose state the lifecycle declares no move the merge makes, is noted in the history by the controller, once for each state it is in, also while it is held: it says the change merged while in that state, and that its ticket is already closed when it is, and the plan keeps the state it declares. The controller makes no move to a state the lifecycle does not declare from there. | Test |
| FR-076-AC-24 | The controller makes the move a batch pack declares due (`when`) on the facts every member's sources give, one after another, so a batch whose members have all merged and closed is not left in an early state; a batch whose facts cannot be read, or whose guard refuses, is listed as not made. | Test |
| FR-076-AC-25 | When the controller carries a change or batch through several moves in one run, each of those events is marked `reached_before_recording`: its time is when the state was seen, not when it was reached. A single move is not marked. | Test |
| FR-076-AC-26 | `reconcile` uses the lifecycle move for the operation from the item's state first. Only in its absence may it use a matching pack `late_discovery` to a lifecycle state, applying its `sets` where facts are stored. It refuses undeclared or structural operations and late discoveries with false or unknown `when` conditions. When `all_members_merged` is required, every change in the batch or landing group must have merged. It records one event marked `reached_before_recording` with the evidence as the reason and the source id, makes no intermediate move, and records nothing for a source id already recorded for the item. | Test |
| FR-076-AC-28 | One guarded controller run or `plan reconcile-many --file` uses one shared GitHub observation for its due changes, batches and landing groups, bounded by 15 seconds across GraphQL and REST requests. `reconcile-many` applies entries through the ordinary per-item guard and idempotence checks and commits only at the initially read plan revision. A refusal leaves the plan unchanged. A GitHub rate-limit refusal includes the server's reset time when supplied; exhausted or rate-limited reads leave affected plan facts and moves unchanged. | Test |
| FR-076-AC-29 | A plan controller reads the shared Linear workspace snapshot without refreshing it. The snapshot must be present, not future-dated, and within the configured cache lifetime. If it is absent or fails these freshness checks, no review evidence is read, dependent facts remain unavailable and moves that need them are not made, including when stale facts would make a move due. Review evidence and cancel times are read as FR-071-AC-15 and FR-071-AC-16 say, so a run where nothing changed makes one Linear request, and the confirmations that are due, for any program. Other Linear requests made by the controller retain `plan.controller` attribution on direct runs or that prefix followed by the full cadence job ID on cadence children, with program and lane when available, in the caller ledger; FR-049's 145-byte job-ID limit keeps the label valid. | Test |
| FR-076-AC-30 | One controller run makes at most eight Linear requests to observe, shared by every Linear client it creates; each page counts before it is sent, and nothing is sent once they are used. Requests that close a ticket, and the reads that check or prove a close, are not observation and are not held back. A read that needs more is done in parts: each page is kept with the place to go on from, and later runs of any program continue it, open and newest pull requests first, until it is complete. Until all the records that can name a pull request are read, its review facts are missing with the reason that they were deferred, never true or false, and so is an unread cancel time. The run's output says how many pull requests and tickets it deferred. | Test |

The test for FR-076-AC-29 drives `Live::for_controller` through the observation route using a counted mock Linear HTTP transport. It verifies that a run which refreshes the workspace makes 64 requests and the controller none, seeds stale cache data that would authorize `EX-1`'s due move, and verifies that the controller does not record the move. Caller-label tests verify `flow.metrics`, `flow.ticket-report`, direct `plan.controller`, and the maximum valid cadence job ID; FR-049's manifest test rejects 146 bytes. `linear::tests::a_controller_run_costs_one_request_after_unrelated_work_in_the_program` runs the controller on 680 pull requests, counts the requests and the deferred reviews of each run until all are read, changes other work the way a live interval does, and counts the requests of the next run. See `linear::tests::controller_request_total_drops_from_paginated_refresh_to_review_reads`, `quota::tests::request_caller_identity_is_command_program_and_lane_only`, `cadence::tests::cadence_job_and_after_success_children_receive_job_attribution`, and `cadence::tests::manifest_caps_caller_job_id_at_145_bytes`.

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the stored plan and its moves.
- [FR-049](./FR-049-cadence.md), the jobs a schedule runs.
