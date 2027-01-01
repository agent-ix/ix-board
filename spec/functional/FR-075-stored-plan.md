---
id: FR-075
title: Store a program's plan and change it only by declared moves
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1022
---
# FR-075: Store a program's plan and change it only by declared moves

## Description

`ix-board plan` SHALL keep a program's plan in its program document and change it only by commands. The plan holds changes, batches and landing groups, each with its lifecycle, its current state, its place in the order and its lane; every command appends its plan events to the factory log ([FR-088](./FR-088-factory-event-log.md)), and the plan holds no history.

States, the operations that move an item between them and every limit SHALL come from the lifecycle and rule pack of the item's kind. ix-board defines no state, transition, guard or limit. An operation the lifecycle does not declare from the item's state is refused.

`plan` reads no tracker and no code host. It writes the program document and its plan events to the factory log in one atomic step ([FR-088](./FR-088-factory-event-log.md)).

## The plan document

The plan is the field `plan` of the program document ([FR-019](./FR-019-program-scope-check.md)), written with its revision check ([FR-055](./FR-055-one-scope.md)). It is not written while it is empty. An ix-board that does not know the field refuses the document, so every host is upgraded before a program gets its first plan item.

| Part | Holds |
|------|-------|
| `changes` | The ticket, which is the id, one repository, and its blast radius once one is recorded ([FR-081](./FR-081-blast-radius-and-risk.md)) |
| `batches` | A name, the repository of its first member and the other repositories of its members ([FR-081](./FR-081-blast-radius-and-risk.md)), its member tickets in order, the batches it waits on and the builds it needs |
| `landing_groups` | A name, one repository and its member batches in merge order, each with the time it joined |
| (none) | The plan holds no history. Each command appends to the factory log one `plan` event per item it changed: when, who, the command, the item, the operation, `from` and `to` (the state before and after; for a `radius set`, the earlier and the new blast radius as JSON text, [FR-081](./FR-081-blast-radius-and-risk.md)), the other items, the reason, a guard that was not checked, and whether the state was reached before the plan recorded it (`reached_before_recording`) |

Every item also has a `status`: the id of its lifecycle, its state, when it entered it, its lane, and while it waits the reason, what it waits on, since when, who recorded it and the state it returns to.

The delivery records and typed waits in [FR-097](./FR-097-deliverables-needs-milestones-targets.md) belong to this same plan. Ticket `delivers` and `needs`, batch waits, named inputs, tracker blockers and milestone links are evaluated at one governing plan revision and evidence cut under [FR-098](./FR-098-release-work-by-needs-and-milestones.md). The Gantt, readiness, forecast and assignment consume that evaluation. A target supplies a date for comparison.

The order of each list is the plan order. A name is unique in the plan and its events, and is never a ticket identifier. The order of the landing groups is the landing order across repositories.

The relay bounds a program document. A plan write that would leave less than 32 KiB of that bound for the rest of the program is refused, so a long plan cannot stop the other program commands.

Batch analysis writes leave a further 8 KiB of the plan allowance for lifecycle
outcomes. Plan writes keep the latest record per analysis kind and move
superseded records into the factory log with the same atomic write.

A `--waits-on` or FR-081 `--depends-on` argument selects endpoints only. The same revision-checked plan edit supplies the matching `DependencyEdge` record, or refers to one already present in `delivery.dependency_edges`. The affected member scope, source and revisioned `why` must resolve uniquely before any write or send. Refuse missing, conflicting or ambiguous edge bindings even when plan recording for the rest of the assignment is optional. A tracker blocker is imported with its original endpoints and scope and is held unresolved until explicitly associated with a qualifying typed plan edge.

## Lifecycles

Each kind has its own rule pack ([FR-071](./FR-071-flow-check.md)), named by flag or environment, without a default:

| Kind | Flag | Environment |
|------|------|-------------|
| change | `--change-pack` | `IX_BOARD_PLAN_CHANGE_PACK` |
| batch | `--batch-pack` | `IX_BOARD_PLAN_BATCH_PACK` |
| landing group | `--landing-pack` | `IX_BOARD_PLAN_LANDING_PACK` |

The pack's `lifecycle_file` has format `lifecycle/1`: `id`, `title`, `states`, and `moves` of `from`, `to`, `operation` and `guard`. A command needs the packs of the kinds it touches. An item whose lifecycle is not the one its pack names is refused.

Three properties are read from the shape of the lifecycle, never from a state's name:

- The start state is the one state no other state leads to. A lifecycle with none or several is an error.
- A state no move leaves is final. An item in a final state takes no further command, and a container in a final state no longer holds its members.
- A state that one operation leaves to several states is a wait. Such an operation returns the item to the state it waited from, and to no other.

## Behavior

### Moves

Every change of state goes through one function. It finds the operation among the lifecycle's moves from the item's state, and refuses otherwise, naming the lifecycle, the state, and either the states the operation is declared from or the operations the state has.

A move that names a guard is made without checking it, and the event and the output say so. A guard is a rule of the pack on the facts as they are after the move, and `lifecycle/1` does not say which facts an operation sets. A guard is never reported as holding.

### Commands that make an operation

A command that changes the plan's own data makes the operation of the same purpose, so data and state change together. `plan move` refuses these operations and names the command.

| Command | Item | Operation |
|---------|------|-----------|
| `plan assign <item> <lane>`, `--none` | the item | `assign`, `unassign` |
| `plan batch add`, `remove`, `merge` | the batch | `add`, `remove`, `merge` |
| `plan batch split`, `plan eject <ticket>` | the batch | `split` |
| `plan landing add` | the group; the batch | `add`; `join_landing` |
| `plan eject <batch>` | the group; the batch | `eject`; `eject` |

When the lifecycle of the item itself declares the operation anywhere, it must be declared from the item's state. When it declares it nowhere, only the plan's data changes.

When the members of a container change, the operation must be declared from the container's state, or the container must still be in its start state, where only the data changes.

`leave_landing` is refused by `plan move` while a landing group that is not final holds the batch.

### Commands

| Command | Effect |
|---------|--------|
| `show [item]` | The plan, or one item with its plan events from the log. Needs no pack. |
| `next --lane <lane>` | What the lane takes next |
| `add <ticket>… --repository <owner/name>` | Puts tickets in the plan as changes in the start state |
| `batch create <name> <ticket>… [--lane]` | A batch of changes, of one repository or several, in the order given |
| `batch add`, `batch remove` | Changes the members; new ones go last |
| `batch split <name> --into <new> <ticket>…` | Moves members to a new batch directly after it, with the same lane |
| `batch merge <into> <from>` | Appends the members of one batch to another and removes the emptied one |
| `landing create <name> --repository <owner/name> [--lane]` | An empty landing group |
| `landing add <group> <batch>` | Adds a batch of the group's repository only, last |
| `landing order <group>`, `order <item>` with `--before <item>`, `--after <item>`, `--first` or `--last` | Moves the item within its queue |
| `assign <item> <lane>` or `--none` | Sets or clears the lane |
| `move <item> <operation> [--to <state>]` | Makes one declared move |
| `hold <item> --reason <text> [--on <edge-ref>] [--operation <name>]` | Makes the declared move into a wait. A dependency wait supplies the exact typed edge; the reason text is explanatory. The operation is needed when the state has several. |
| `release <item>` | Makes the declared move back to the state the item waited from |
| `eject <item> --reason <text>` | Takes a member out of its batch or landing group; the others stay in order |
| `radius set <ticket>`, `radius show <ticket>` | Records or prints a change's blast radius ([FR-081](./FR-081-blast-radius-and-risk.md)) |
| `batch waits-on <name> [<batch>...]`, `batch create --waits-on <batch>` | Replaces the wait list with FR-097 edge bindings supplied in the same structured edit or independently resolved to existing typed plan records for the exact batch/member endpoints. A bare batch selector with no eligible binding refuses. An empty list clears the declared batch waits. |
| `batch build <name> --purpose <text> [--request <id>]` | Records a build the batch needs, or the ix-build request once it was submitted |
| `queue` | The merge queue and the builds |
| `batch verify <name> [--target]… [--review-method]… [--review-scope] [--review-rounds]` | Records how the batch is tested and reviewed |
| `reconcile <item> <operation> --evidence <text> [--source <id>]` | Records an outcome seen after it happened by one declared move, marked as reached before recording |

A ticket is in one batch that is not final, and a batch in one landing group that is not final. A batch keeps at least one member. The members of a batch in such a landing group do not change.

A wait entered from a wait keeps the state the first one is to return to.

### Waves, builds and the merge queue

A batch records the batches it waits on (`waits_on`) and the builds it needs (`builds`: a purpose, the ix-build request once submitted, and what it read back when it ended without passing). A wave is derived from the waits and never stored: wave 1 is the batches that wait on no batch that is not over, and a batch is in the wave after the last wave of any open batch it waits on. `show` lists the waves with what each waits for. A wait that names no batch of the plan, the batch itself, a batch twice, or a cycle is refused. A qualified unsatisfied change edge to another batch contributes a derived batch wait. The wave view may coalesce those batch links while retaining the underlying task edges and typed reasons. A batch that is never placed because its waits lead back to itself is listed as cyclic. An edge with a missing required endpoint or reason is unresolved and withholds the affected task; it yields no forecast date until resolved.

`queue` prints the landing groups in landing order, each with its batches in merge order, the open batches that are in no open group and so wait to merge, and every recorded build with its state read from `ix-build status`; a build that cannot be read says why, and one that failed keeps what it read.

### Recording an assignment

`fleet assign` records the assignment in the plan before it sends anything, when the program has a plan or a change or batch pack is named. An optional recording failure warns and the assignment goes on. `--require-plan` refuses that assignment. A refused or unavailable mandatory handoff evaluation always prevents sending under [FR-055-AC-27](./FR-055-one-scope.md#acceptance-criteria), including when `--require-plan` is off. A ticket that is not in the plan is added (it needs `--repository`); the tickets are put in one batch, in the order given, named by `--batch` or from the first ticket, with `--waits-on` batches, `--depends-on` tickets resolved to typed radius dependencies, and a `--risk` with `--reason` for tickets that have no level. The ticket, the batch and their lane go through the moves a pack marks `on_assign`, one after another from the item's state, each only where its lifecycle declares it; ix-board names no state. What the plan already holds is reused: a batch, risk levels, waits and dependencies are supplied only where missing. An assignment that the relay or the lane checks then refuse takes its record back when the plan is as the record left it. A send whose outcome is unknown keeps the record. After a send the batch keeps the lane, the relay's commit time as the assignment's id and the plan revision it was sent from (`dispatch`); the first dispatch is the baseline: a retried send, or a replan, does not replace it.

A state the plan sees only after it happened is recorded by `reconcile`. It uses the move the lifecycle declares for the operation from the item's state. Only when there is no such move may it use the pack's `late_discovery` for that operation and state ([FR-088](./FR-088-factory-event-log.md)). The target must belong to the lifecycle and the plan's sources must establish every `when` condition. Evidence and source text supply no facts. The move applies the declared `sets` where the plan stores facts, marks the event `reached_before_recording`, names the evidence and the source id (seeing the same id again for the item records nothing), and makes no intermediate move.

`show` explains why `plan next` withholds each open batch and change, including a wait on an unfinished batch. It uses the same factory log evidence as `plan next` and reads each assigned item in the run for its lane. It moves nothing.

### Queues

The queue of an item is its container's members when it is in one that is not final. Otherwise it is the items of its kind in the same state that are in no such container. For a landing group it is all landing groups.

`next` looks at every item that is not final and in no container that is not final. It leaves out an item that waits, listing it with the reason, an item another lane holds, and an item without a lane that could not be assigned from its state. It leaves out a change when the batch of the last plan `moved` event of the log that put it into a batch or took it out still holds it and has ended, because no command moves its members when the batch ends, and lists it apart with the batch and its final state. A change that went on to a later batch, or was taken out of one (remove, eject, split, merge), is not left out for an earlier batch, and an ended landing group leaves out nothing: its batches may still land. It gives the lane's own items before those without a lane; then landing groups, batches and changes in that order; then the state furthest along in the lifecycle's list; then the plan order. The first is the next one, with the operations declared from its state.

### Limits

`batch create`, `batch add`, `batch merge` and `landing add` run every rule of the pack that has a limit on the container as it would be, with the evaluator of FR-071. A broken rule refuses the command, naming the limit, its amount and the record that declares it. A rule that cannot be told is listed in the output with the facts that are missing.

The plan supplies these facts, by name:

| Fact | Value |
|------|-------|
| `members` | How many members the container has |
| `observed_at` | The time of the command |
| `first_member_at` | When the first member still in the group joined; null for an empty group |
| `taking_members` | Whether the lifecycle declares `add` from the group's state |

### Facts for the flow check

For a change of the flow check the plan gives `assigned` and `ticket_ready` when its source gave none. `plan::facts::supply` does this, and `flow check` calls it before the evaluation, so FR-071 reads the plan for these two facts.

- `ticket_ready` is true when every ticket of the change has been in a state that the pack's `states` names by `ticket_ready` true, and false when one ticket has not.
- `assigned` is true when a ticket has a lane, its own or its batch's, and false when none has.

A ticket that is not in the plan, or a plan of another lifecycle, leaves the fact missing with the reason, unless another ticket settles it.

### Writes

A write names who made it: the caller's verified lane address, else the local user. Without `--revision` a command that meets a concurrent write reads the program again and repeats its checks. With `--revision <n>` it is refused unless the program is at that revision. The program document and the command's events are written in one atomic step in the relay ([FR-088](./FR-088-factory-event-log.md)): a refused command writes and appends nothing, and the plan keeps no record of applied commands.

| Exit | Meaning |
|------|---------|
| 0 | done |
| 2 | refused: the move, the limit, the revision or the plan does not allow it |
| 1 | `landing test`: the group's test ran and failed; the failure is recorded |
| 3 | an unknown item or program, a missing or malformed pack, or no evaluator |
| 4 | the program store or a rule run failed, the relay could not be reached, so the program document and the log could not be written together ([FR-088](./FR-088-factory-event-log.md)) |

### Deliverables, needs, milestones and targets

The plan also keeps what each ticket delivers and needs, the milestones and the targets, in its field
`delivery` ([FR-097](./FR-097-deliverables-needs-milestones-targets.md)).

### Named handoffs

A plan may declare an agreed interface, landed implementation or accepted result once as a named output of a producing change. Each use names the exact operation of a consuming change. The output names the expected scope and revision, its operational owner, and the verified identity authorized to attest the result. An external producer is explicit. A selected forward path binds internal operations by source, operation and destination to the content identity of the existing lifecycle. Retry and compensation moves are governed by the lifecycle independently of the forward path.

`plan handoff set <file> --revision N` records the paths, outputs and uses from a structured document. A verified planner or coordinator may optionally list legacy change dependencies to replace in this write. The replacement must name the same provider and consumer. `plan handoff show` reports direct uses, downstream paths, and operation decisions as text or JSON, with optional provider, output and consumer filters. `plan handoff attest <file> --revision N` records an authorized issuer's exact observation. `plan handoff revoke <provider> <output> --revision N` withdraws the current observations of that output. These writes require the verified relay caller, and each has an atomic history. Unchanged submissions succeed at the same revision.

The declaration file has `paths`, `outputs`, `uses` and optional `replace_legacy` arrays. A path gives `change` and an ordered `operations` list. Each operation uses `change`, `from`, `operation` and `to`. The optional path `lifecycle` is the content identity printed by `plan handoff show`. An output gives `id` (`provider` and `output`), `produced_at` (omitted for an external input), `owner`, `issuer` and `scope`. The scope's `kind` is `agreed_interface`, `landed_code` or `witnessed_proof`. Accepted results continue to use `witnessed_proof` in stored plans and observations. A use gives `input` (the output ID) and `operation` (its consumer transition). A legacy replacement gives the old `provider` and `consumer` IDs.

An attestation gives `output`, the declaration `revision` printed by `plan handoff show`, the exact `scope`, a durable `reference`, and optional `expires_at_ms`. The landed-code scope names the complete repository commit ID and the target on which it landed. The command's `--revision` still names the current program revision. The editor obtains the issuer from the verified relay session, and the issuing authority vouches for the referenced decision, landing or witness receipt. The stored program and its atomic event stream are the trust boundary for reads.

For member admission, the path's `admissions` list identifies exact batch transitions using `subject: batch_member`. The `change` stays the member ticket through batch edits. The editor records the governing binding content identity and applies a declared code input to both eligible starting states. A member attestation includes its typed `source` and `occurred_at`. The editor records the publication time separately.

The declaration file can supply `waves`, `environments`, and `resource_needs`. A wave records `id`, `order`, `name`, `purpose`, `milestone`, and ordered `members`. An environment records its `id`, approved `owner`, and booking `source`. An operation's resource need identifies the environment. `plan handoff book <file> --revision N` confirms a window with `program`, `need`, `booking`, `source`, `from`, `until`, and `observed_at`. The verified environment owner can withdraw it using `plan handoff withdraw-booking <booking> --revision N`.

## Acceptance Criteria

For a named batch admission, resolve the exact member and transition in the governing lifecycle and handoff binding export. Before assignment or dispatch, check every admitted member at the committing revision. Validate an owner's confirmed resource booking under the same revisioned editing boundary.

Board checks its own named gates using the verified exports. Existing exports retain their content identities and legacy protected-runtime reservation metadata remains readable as historical data. Board checks the declared transitions and Board entrypoints for assignment, admission and build dispatch. A named integration operation retains its landed-code input.

The controller and native case-close route identify a governed close by the unique declared forward operation with named inputs and a trigger that matches `tracker.ticket_closed` and its empty payload. A named tracker close with an unusable trigger or with cancellation or return semantics is refused before a provider request. They check the exact operation and its named inputs against the verified governing records. A named close can use accepted results from the plan without a separate close-proof export binding. The controller commits authorization at the evaluated plan revision before requesting the provider effect. A read-only pass produces no provider effect. The controller reconciles an unresolved authorization from a fresh tracker read. It may authorize another attempt only when the tracker confirms the ticket is open, the previous authorization can no longer send, and the current revision and evidence permit closure. A changed or unavailable governing export withholds an affected close, including a historical close that declares a named input without an export revision. New governed uses require a typed evidence source and occurrence time. A historical observation without either has legacy coverage and cannot satisfy a newly governed use.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-075-AC-1 | The plan is stored in the program document and read back unchanged; an empty plan leaves the document without the field; other program edits keep the plan. | Test |
| FR-075-AC-2 | A declared move changes the state and its time and records one event with who, when, the command, the operation and both states. | Test |
| FR-075-AC-3 | An operation the lifecycle does not declare is refused naming the lifecycle, and one declared from other states only is refused naming the item's state and those states. Nothing is written. | Test |
| FR-075-AC-4 | A lifecycle with another format, an unknown field, an id other than the pack's, a move to an undeclared state or no single start state is an error with exit 3, as is an item of another lifecycle and a pack that is needed and not named. | Test |
| FR-075-AC-5 | A move with a guard is recorded and printed as not checked, naming the guard. | Test |
| FR-075-AC-6 | `hold` records the reason, what is waited on and the state left; `release` returns to that state only; a wait entered from a wait keeps it. `move` into a wait is refused. | Test |
| FR-075-AC-7 | Batch create, add, remove, split, merge and eject keep the order of the members and record an event naming those moved. A member of another live batch and removing the last member are refused. | Test |
| FR-075-AC-8 | Members of a container past its start state change only by a declared operation, which is made with the change; `plan move` refuses that operation and names the command. | Test |
| FR-075-AC-9 | `landing add` moves the group and the batch by their declared operations in one write, and `eject` takes the batch out by its own while the others stay in order. A batch of another repository, or with members in another repository, is refused. | Test |
| FR-075-AC-10 | `order` moves an item within its queue only; the other items keep their order. | Test |
| FR-075-AC-11 | `next` gives the lane's own items before unassigned ones, follows the state and plan order, lists waiting items with their reason, and offers no item that is final, in a live container, held by another lane or not assignable from its state. A change that its last batch command left in a batch that ended is left out and listed apart with that batch and its final state; a change that went on to a later batch or was taken out of one, and a batch of an ended landing group, are not. | Test |
| FR-075-AC-12 | A command that would break a limit rule of the pack is refused naming the limit, its amount and its source, and nothing is written. A limit rule that cannot be told is listed with its missing facts. | Test |
| FR-075-AC-13 | A command with `--revision` refuses an initial revision mismatch and any revision change during the command. A command with no supplied revision applies to the current program. | Test |
| FR-075-AC-14 | `assign` makes the lifecycle's operation when it declares one and only sets the lane when it does not; an item in a final state is refused. | Test |
| FR-075-AC-15 | The plan gives `ticket_ready` and `assigned` as stated, never replaces a fact that was read, and leaves a fact missing with the reason when a ticket is not in the plan. | Test |
| FR-075-AC-16 | `show` prints the plan or one item with its events as text and as JSON, without a pack. | Test |
| FR-075-AC-17 | A write that would leave less than the reserve of the document bound is refused. | Test |
| FR-075-AC-18 | A change whose state no move leaves is stored as `ended` and printed so by `show --json`, so a reader of the plan needs no lifecycle to tell finished work from planned work. | Test |
| FR-075-AC-19 | A batch's waits give waves: batches that wait on no open batch are wave 1, a batch is in the wave after the last wave of the open batches it waits on, and a batch that waits on one that ended is not held by it. `show` prints and returns the waves. A wait on an unknown batch, on itself, twice, or in a cycle is refused and nothing is written; merging batches moves waits on the removed batch to the one that stays, and a merge after which the batches would wait on one another is refused. | Test |
| FR-075-AC-20 | `batch build` records a build need and later its request; `queue` lists landing groups in landing order with members in merge order, open batches in no open group, and each build with the state `ix-build status` gives, or why it could not be read. | Test |
| FR-075-AC-21 | Recording an assignment adds the tickets that are not in the plan (refused without a repository), puts them in one batch in the given order with its waits, dependencies and risk, and sets the lane on the batch and on each ticket whose lifecycle lets it take one; recording the same assignment again adds nothing. | Test |
| FR-075-AC-22 | An optional assignment record that cannot be made (a ticket outside the plan without a repository, tickets in several batches, a missing pack, a refused move) writes nothing and is a warning, and with `--require-plan` is refused before any send; a refused or unavailable mandatory handoff evaluation prevents sending under FR-055-AC-27; a record whose assignment the relay or a check then refused, including a Block send confirmed not committed, is taken back when the plan is unchanged since, and left, with the reason, when it is not; a send whose outcome is unknown keeps it. | Test |
| FR-075-AC-23 | Operations a pack marks `on_assign` are made on the ticket and the batch when they are given to a lane, in the order the lifecycle allows from the state they are in, each only when declared from that state; a move whose guard refuses refuses the assignment. Assignment never approves: an item that is in a state from which no such move is declared is recorded and stays there, with a note naming the moves open from it. | Test |
| FR-075-AC-24 | After a send the batch records the lane, the relay's commit time, the plan revision and its ordered tickets: the first dispatch is the baseline, a retry of the same send changes nothing and another lane cannot replace it. | Test |
| FR-075-AC-26 | `batch build --target` and `batch verify` record a build's targets and a batch's test targets, review methods, review scope and review rounds; `show` prints them. A `verify` that names nothing is refused. | Test |
| FR-075-AC-27 | An event-backed plan write stores the latest analysis per kind and preserves superseded records, including pre-existing records, as activities in the same atomic write. A refused write leaves both the records and the log unchanged. | Test |
| FR-075-AC-28 | `plan show` reports write-encoded document size and remaining bytes for plan and analysis writes. A plan write migrates legacy inline events to the factory log. An analysis write may not use the 8 KiB reserved within the plan allowance for other plan writes. | Test |
| FR-075-AC-29 | Ordinary program edits retain legacy inline history. `plan restore-history` with the current revision can recover events from a verified older full export of the same program when inline history is absent. Recovery keeps the current plan, scope and lanes, orders recovered legacy events ahead of newer activities, and appends nothing when retried with the same events. | Test |
| FR-075-AC-25 | `show` lists for each open batch and change what `plan next` withholds it for or lists it as waiting for, including an explicit wait on an unfinished batch. It takes its explanation from `plan next`, makes no move and reads no projection. | Test |
| FR-075-AC-30 | A verified planner or coordinator declares named outputs, lifecycle-bound forward paths and their uses at an expected revision, with no write after a malformed binding, conflict, or a cycle across named operations and existing waits. Legacy plans retain their wire form and wait semantics. | Test |
| FR-075-AC-31 | The same journal and program revision reconstruct named outputs, uses, attestations and withdrawals. Query by producer, output or consumer shows their direct uses, transitive operation paths, and the reason and owner of every unmet input. | Test |
| FR-075-AC-32 | Only the verified, configured issuer can attest an output. The observation matches the named version, scope, and kind exactly and carries the relevant decision, landed revision or independent proof reference. An expired, conflicting, missing, revoked, or wrong-version observation leaves the input unmet. A producer or consumer cannot attest its own proof. An identical observation changes nothing. | Test |
| FR-075-AC-33 | Missing or unavailable evidence for one admitted member prevents the whole proposed dispatch. An independent member may be admitted separately. Both code starts use their exact exported transitions. Governed closure uses the unique named plan operation with the tracker-close trigger, requires its declared inputs before the tracker call, and retains the change's own close obligations and pending-close recovery. | Test |
| FR-075-AC-34 | The CLI parser rejects the retired `plan handoff protected-provider` command. On Linux the parser still recognizes the separate `review protected-provider` command. | Test |

## Dependencies

- [FR-019](./FR-019-program-scope-check.md), the program document.
- [FR-055](./FR-055-one-scope.md), the program store and its revision check.
- [FR-071](./FR-071-flow-check.md), the rule pack and the evaluator.
