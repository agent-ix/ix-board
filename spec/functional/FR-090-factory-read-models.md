---
id: FR-090
title: Derive the timeline, why-not-moving, merge queue and reports from the log
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-089"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
provenance:
  source: SWM-1160
---
# FR-090: Derive the timeline, why-not-moving, merge queue and reports from the log

## Description

`ix-board factory view --program <P> [--at <time>] [--known-at <time>] [--section <name>]… [--json]` SHALL print the program's read models, each a pure function of the log ([FR-088](./FR-088-factory-event-log.md)) and the plan's intent ([FR-075](./FR-075-stored-plan.md)), as one `factory-view/1` document. It reads the program's stream in the relay directly, from any host, and writes nothing. A section that cannot be derived is `unavailable` with its code; the other sections are still given.

## Behavior

### Sections

| Section | Content |
|---------|---------|
| `coverage` | for each source: the time of its latest event, its open gaps, and `fresh`, `stale` or `unavailable`; the count of events and of late events |
| `timeline` | one row per batch in plan order, expandable to tickets in merge order and their pull requests: lane, recorded state and its age, the state the fold derives, the last observed activity with its time, what it waits on, who owns the wait, the forecast range or `no estimate` with its reason, and every disagreement |
| `waves` | batches that could run side by side and what each wave waits for, derived from the plan's waits and radii; cycles and unresolved waits are listed; independent chains have no barrier |
| `why_not_moving` | for each open batch and change that is not progressing, its holds in order |
| `merge_queue` | landing groups in landing order, their batches in merge order, base, the build that tests each group and its outcome only when the group subject and plan both record the same base (even with a submitted request id), eligible work outside any group, and each position's place |
| `delivery` | what is delivered, what is left and what it waits on ([FR-099](./FR-099-what-is-left.md)) and when it is forecast ([FR-100](./FR-100-forecast-what-is-delivered.md)), only when it is asked for by name |
| `builds` | builds queued, running and failed with rank, wait cause and the batch or tickets each serves; a shared build is one entry against each served ticket |
| `reports` | planned against actual for each batch and ticket: files, builds, test minutes, review methods and rounds, findings, tokens by role and model, time in each stage; an absent figure is `not recorded` with its reason |
| `readings` | the newest reading of each change in `flow-observation/1` shape, for the process viewer |
| `scoreboard` | issued forecasts scored ([FR-091](./FR-091-forecasts-and-resource-scheduling.md)) |
| `stalls`, `interventions` | live stalls; the interventions of the round and the latest round's `effects[]` of kind `intervention` ([FR-092](./FR-092-stalls-and-interventions.md), [FR-087](./FR-087-flow-round.md)) |

### Disagreements

A row names a disagreement when two sources give different answers, and shows both with their times: a change the plan records as Planned while the fold derived Merged (`merge observed, plan still Planned`); a batch the plan has started with no activity event; a landing group the plan has landing while its test failed. A disagreement is data. It moves nothing.

### Why not moving

A hold is one of a closed set, each with the evidence that gives it:

| Hold | Evidence |
|------|----------|
| `dependency_open` | the open tickets that block it, with their source (tracker blocker, radius, agent-declared) |
| `waits_on_batch` | the open batches |
| `file_conflict` | the change in progress that touches the same files |
| `lane_busy` | the work the lane holds |
| `host_capacity` | the build's wait cause and what each host has free against what it asks |
| `review_pending`, `findings_open` | the pull request and head |
| `merge_position` | the group, the batches ahead and the base |
| `manual_hold` | the reason and who is waited on |
| `deliverable_open`, `milestone_open` | the need or the milestone that is not met, as [FR-098](./FR-098-release-work-by-needs-and-milestones.md#holds) gives them |
| `source_missing` | the source whose silence leaves the cause unknown |

The holds come from one function, `eligibility`, that the build of this requirement extracts from `plan next` (`plan/queue.rs`) and the two `explain()` functions of `plan show`, which hold today's withholding rules; it is extended by the plan's holds and by capacity and merge facts. `plan next` and this view call it; neither models it again. A dependency that was met releases only the work that waited on it: a ticket whose own prerequisites are done is offered without waiting for unrelated members of its batch. When a required source could not be read, the affected item has a `source_missing` hold.

For Repo, dispatch needs a read when the item has a linked pull request or a batch has frozen pull-request heads. An open gap applies to the referenced repositories within its declared scope. An unscoped gap applies to every such prerequisite. A scoped gap in another repository supplies no evidence about a referenced pull request, so its own observation must still be present. Work without a pull-request prerequisite can be offered during incomplete Repo coverage. Operations that require a live repository observation still check that evidence before moving. Coverage continues to report the original gaps.

File reservations cover the unfinished changes in each item. A non-final change state reached only by transitions that establish merge releases that change's files while tracker closure is due. A batch's recorded lifecycle-final landing releases a member's stale file reservation when that exact membership still holds and there is no later change state or competing open batch for the member. Newer assignment evidence keeps a reservation when it conflicts with either release. Other unfinished members still reserve their files. A tracker state alone supplies neither proof. Explicit dependency and batch waits continue to apply.

### Waves, overlap and observed work

Waves are derived from plan waits, the tickets' dependencies and radii. A wave of several batches says they could overlap, and says it is not certain where a radius, a file list or a capacity is missing. Actual overlap is shown only for intervals the log observed. Assigned, started and waiting work are shown apart.

### Empty, absent and failed

A successful read of a plan with no batch and no change is `no plan recorded`. A read that failed is `unavailable` with its code, and is never shown as empty. A forecast of another plan revision than the plan shown is named. A failed forecast or missing telemetry leaves the plan visible.

## Acceptance Criteria

The versioned operation projection identifies the program, plan revision, observation cut and governing model. It carries explicit delivery waves, operation edges, direct and downstream consumers, evidence decisions, planned and observed stages, and operation joins to forecast and resource coverage. Compute the complete projection before section selection.

`factory view --operation-model` requests the version 2 result. Gantt loads the required issue archive even when it is the only consumer of forecasts. Each view joins the issuance events for its own archive contract at the requested cut. An unavailable archive, an absent operation range, and an issued range from another revision remain distinguishable. The Gantt details name how many batches each general lane of the program works on at once.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-090-AC-1 | `factory view --json` is `factory-view/1`, reads back as the same value, and the same log gives the same bytes. | Test |
| FR-090-AC-2 | The timeline lists batches in stored order with lane, recorded state and age, the fold's state, the last observed activity and time, the wait and its owner, and the forecast or `no estimate` with its reason. | Test |
| FR-090-AC-3 | A merge in the log on a change the plan records as Planned shows `merge observed, plan still Planned` with both times and the evidence, and changes nothing. | Test |
| FR-090-AC-4 | A successful empty read gives `no plan recorded`; a failed read, a mismatched revision, missing telemetry and a failed forecast are each shown as what they are, and the plan stays visible. | Test |
| FR-090-AC-5 | `plan next` and `why_not_moving` use one `eligibility` function; a test that changes it changes both, and a hold appears in the view exactly when `plan next` withholds the item for it. | Test |
| FR-090-AC-6 | A ticket whose own prerequisites are done is offered when its batch's other members are not done. | Test |
| FR-090-AC-7 | A source that could not be read gives `source_missing` for the holds that need it and never an empty list. | Test |
| FR-090-AC-8 | Waves have no barrier between independent chains, list cycles and unresolved waits, and say a wave could overlap where a radius is missing. | Test |
| FR-090-AC-9 | A build shared by a group is one entry against each served ticket and counts once in every total. | Test |
| FR-090-AC-10 | Eligible work outside a landing group and a reserved place in a group are shown apart, with the position of the second. | Test |
| FR-090-AC-11 | The reports set the plan's baseline, frozen at dispatch, against the actual figures and name each gap. | Test |
| FR-090-AC-12 | `--at` and `--known-at` give the view as it was and as it was known, and a late event is listed where it changed a row. | Test |
| FR-090-AC-13 | `coverage` gives each source's latest event time, open gaps and freshness; a stale or unavailable source is named in every section it affects. | Test |
| FR-090-AC-14 | The command writes nothing: no log, plan, store or tracker. | Inspection |
| FR-090-AC-15 | At the same plan revision and observation cut, next, why and the wave data supplied to the Gantt use the same operation-level decisions. Stable operation IDs, paths and wave levels preserve parallel roots, separate stages in one batch, and mandatory external holds without guessing a release. | Test |
| FR-090-AC-16 | Selecting a section or hiding a row changes neither placement nor holds. Declared wave membership, forecast references, sources and missing joins are available at the same projection revision and cutoff. | Test |
| FR-090-AC-17 | The Gantt details give the slots of each lane without a binding, one where the program names none, and no lane that is bound to a duty. Without the details no lane is given. | Test |
| FR-090-AC-18 | With Repo coverage unavailable, dispatch withholds each item that has an unread linked or frozen pull request in the affected repository and reports the `source_missing` hold for that item. Items without that prerequisite or with observed prerequisites outside the scoped gap remain eligible when otherwise clear, while the gap remains in coverage. | Test |
| FR-090-AC-19 | `plan next`, assignment admission for work governed by named handoffs, and `why_not_moving` reserve files for unfinished changes. An unambiguously merged change and stale members of an exact recorded lifecycle-final landing release their own files. A newer assignment, competing open membership or another unfinished member retains its reservation. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the log and the replay.
- [FR-089](./FR-089-factory-model-and-contracts.md), the types and codes.
- [FR-075](./FR-075-stored-plan.md), the plan, `plan next` and the waves.
