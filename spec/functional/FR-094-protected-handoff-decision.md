---
id: FR-094
title: Answer whether a protected operation's named inputs are met
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-081"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-089"
    type: depends_on
---
# FR-094: Answer whether a protected operation's named inputs are met

## Description

`ix-board plan handoff protected-provider --config <file>` SHALL let one host-pinned
protected runtime ask, over a private Unix socket, whether the named inputs of one exact
operation are met in the current stored plan. The answer is one typed decision from the
evaluator that gates `plan` commands ([FR-081](./FR-081-blast-radius-and-risk.md)).

The answer covers the named inputs only. Tracker blockers, assignment, role, review, hold,
effect and provider authority stay with their owners. The caller binds the answer to its
own case and orders it against its own effect. The reports of `factory view`, `plan show`
and `plan handoff show` are read models and are not this answer.

## Configuration

The configuration is a JSON file of mode 0600, owned by the service user, in a directory
of mode 0700, and has at most 8 KiB. Its values come from the host. A request cannot
change them.

| Field | Meaning |
|-------|---------|
| `schema` | `1`. |
| `socket` | Absolute path `handoff-<32 lowercase hex digits>.sock` in a private directory. |
| `runtime` | The one caller: `pid`, its start time `start_ticks`, and the `executable_device` and `executable_inode` of its program. |
| `scope.tenant`, `scope.case` | The caller's case, returned with each answer. |
| `scope.program` | The one program whose plan is read. |
| `scope.governing` | The `handoffs` and `lifecycle` content identities the case was approved under, for each subject that `scope.operations` names. |
| `scope.operations` | The exact operations the caller may ask about. |

The rule packs are those of the `plan` command, named on the service's command line or in
its environment.

## Request

One connection carries one request: one JSON line `{schema, challenge, request}` of at most
512 KiB, after which the caller shuts down its write side. The service reads for at most
five seconds without data. `request` has these fields and no others.

| Field | Meaning |
|-------|---------|
| `kind` | `evaluate_named_prerequisites`. |
| `program` | The configured program. |
| `expected_plan_revision` | The plan revision the case step was approved at. |
| `cut` | `at`, the occurrence cutoff of the case step, and `known_at`, its recording cutoff when that is distinct. |
| `operation` | The change, subject, source state, operation and target state. |
| `batch` | The live batch, required for a `batch_member` and refused for a `change`. |
| `lane` | The lane that the effect gives the work to. Required for `assign` and `dispatch`, and refused for any other effect. |
| `before` | The effect the caller is about to make, as the export names it: `assign`, `dispatch`, `start_build`, `merge` or `close`. |
| `governing` | The `handoffs` and `lifecycle` identities of the operation's subject. |
| `correlation` | The caller's command or reservation identity, returned unchanged. |

## Decision

An answer is one JSON line `{schema, challenge, result}`. `result` returns the
`correlation`, `tenant`, `case`, `program`, `operation`, `batch`, `lane`, `before`,
`governing` and requested `cut`, the `plan_revision` that was read, the time `evaluated_at`
of the service's own clock, and one `decision`.

| `verdict` | Content |
|-----------|---------|
| `satisfied` | `inputs`, and `expires_at_ms`, the earliest expiry of an input, when one expires. |
| `held` | `holds`, one entry for each unmet input. |
| `unavailable` | `reason`, a code of the last table of this section. |

A field whose name ends in `_ms` is in Unix milliseconds. Every other time is RFC 3339 text.

| Field of an input | Meaning |
|-------------------|---------|
| `input` | The required output: `provider` and `output`. |
| `declared_at` | The plan revision of its declaration. |
| `scope`, `issuer`, `reference`, `source` | The scope, the verified issuer, the reference and the typed source of the accepted observation. |
| `occurred_at`, `recorded_at_ms`, `expires_at_ms` | When it occurred, was recorded and expires. |

| Field of a hold | Meaning |
|-----------------|---------|
| `operation` | The operation that is held: the one asked about, the same admission of another member of its batch, or the admission still ahead of an assigned change. |
| `input`, `owner` | The unmet output and who supplies it. |
| `expected`, `declared_at` | The scope that its evidence must have and the plan revision of its declaration. |
| `reason` | `unobserved`, `expired`, `withdrawn`, `conflicting` or `unverified`. |

| `reason` | The decision cannot be made because |
|----------|-------------------------------------|
| `plan_unavailable` | The program's plan cannot be read. |
| `plan_revision_changed` | The plan is at another revision than the expected one. |
| `model_unverified` | A rule pack, lifecycle or handoff export is missing, changed or not the approved one, or the plan's path, change or batch follows another one. This includes the batch export when an admission comes before the operation, and the change export when the plan declares admissions. |
| `operation_unbound` | The export has no protected runtime check for this operation and effect. |
| `operation_undeclared` | The change's path in the plan does not have this exact operation. |
| `batch_changed` | The change is not in the named live batch. |
| `operation_not_current` | The change has ended or waits, or the item that moves is in neither the source nor the target state of the operation. For a `batch_member` that item is the batch, which must not have ended or wait, and in the target state the plan must hold the member's admission. |
| `cut_unusable` | The cut is later than the service's clock, its `known_at` is earlier than its `at`, or evidence of a required input was recorded or occurred after it. |

The checks run in the order of this table and the first that fails is returned. `held` and
`unavailable` both withhold the operation. Only `satisfied` meets the named inputs.

## Behavior

- The stored evidence is part of the plan document. One read of that document at one
  revision supplies the plan, the declarations and the evidence of an answer, and its
  revision is the durable position of that evidence.
- A batch dispatch moves its members together. For a `batch_member` the answer covers the
  same admission of every member of the batch, as the gate of a batch admission does.
- For `assign` the answer covers the member admission that is still ahead of the change too,
  as the gate of `plan assign` does.
- For `assign` and `dispatch` the evidence is judged twice: with the lanes the plan holds, and
  with the change, or every member of the batch, on the proposed `lane`. Both must meet the
  inputs, because a lane cannot supply its own witnessed proof.
- An operation in its target state is answered too, however the item got there, because the
  plan can record a move before the caller makes its effect. The answer is about the
  operation asked, never the one after it. Whether that effect was already made is the
  caller's to know.
- A plan at another revision is never evaluated in place of the expected one.
- Every request reads the plan and the exports again and uses the service's clock for
  expiry. No answer is kept or repeated for a later request.
- A withdrawal recorded after an answer is not in that answer. The caller SHALL NOT treat
  an answer as a permission that lasts.
- Cancellation and recovery operations have no protected entry in the export. They keep
  the routes that authorize them now.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-094-AC-1 | The service answers only a peer whose user, process id, start time and executable are the configured ones. A configuration or socket directory that others can enter, a configuration that others can read, a malformed configuration, a second frame or an oversized frame is refused. The socket has mode 0600. The service removes it when it returns, and refuses to start on a name that is still there, so each launch takes a new name. | Test |
| FR-094-AC-2 | A request with another schema, an unknown field, or a program, operation or governing identity outside the configuration gets no answer and no plan data, and the plan is not read for it. The service then serves the next request. | Test |
| FR-094-AC-3 | For an operation whose required inputs are all met, directly and through its earlier operations, the answer is `satisfied` and names each input's declaration revision, issuer, scope, source and times, and the earliest expiry. An operation of the path that needs no input is `satisfied` with an empty list. | Test |
| FR-094-AC-4 | A missing, expired, withdrawn, conflicting or unverified required input gives `held` with that reason, the output and its owner, also when it is an input of another member of the batch. The held operation does not change the answer for an operation that does not depend on that input. | Test |
| FR-094-AC-5 | Each reason of the table is returned for its cause, and no input data accompanies it. | Test |
| FR-094-AC-6 | The decision and the gate of `plan` commands agree for the same plan, operation, batch, lane, rules and time, and with a rule pack missing both withhold an operation whose earlier admission it governs. | Test |
| FR-094-AC-7 | Every answer returns the request's challenge and correlation, the configured tenant and case, the evaluated plan revision and the service's evaluation time. A withdrawal or an expiry between two requests changes the second answer. | Test |

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the stored plan, its revisions and its rule packs.
- [FR-081](./FR-081-blast-radius-and-risk.md), the evaluator of named handoffs.
- [FR-089](./FR-089-factory-model-and-contracts.md), the shared operation, output and observation types.
- [FR-066](./FR-066-review-post.md), the first service on the same private socket transport.
