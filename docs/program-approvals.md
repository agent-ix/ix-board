# Approve a fixed queue and start a project

An approval authorizes a specific list of tickets or one project start.
Lane scope records the work already assigned. Newly discovered tickets require
another approval.

Upgrade every program document reader before writing the first grant. Older
readers, including ix-board 0.20, reject unfamiliar fields. Programs without
grants retain their existing document shape. To roll back, stop the effect
watchers and revoke all grants with the upgraded CLI before downgrading.

## Approve work as the planner

Run these examples in the configured planner session. Replace the project ID,
lane and tickets with the program's actual references.

```bash
ix-board program show SWM --json
ix-board program approve-queue SWM core --lane host:swm:code SWM-3 SWM-1 SWM-2
ix-board program approve-start SWM PROJECT_UUID --after SWM-4
ix-board lead recover --program SWM
```

Repeat `--lane` for each eligible general delivery lane. A lane and ticket can
each belong to only one approved queue at a time. Bound service lanes require
their existing request workflow. The default inventory target is two
actionable tickets per lane. Use `--target-inventory 1` for serial work. The
target controls assigned inventory. Worker slots and host admission still
govern execution.

The planner can authorize a planned or backlog project within program scope.
Repeat `--after` for each prerequisite ticket that must be completed. Omitting
`--after` authorizes immediate start when activation is enabled. The grant
binds to the exact Linear project ID and update stamp. A changed project
requires fresh approval. A paused project stays paused.

## Inspect before enabling effects

`program show --json` includes the approved lists and project grants in
`automation`. The default `lead recover` output includes the preview under
`automation.queues` and `automation.starts`. For each lane, inspect
`inventory.actionable`, `inventory.append`, `inventory.unavailable`,
`suppressed` and `error`. An empty policy appears as null in recovery.
Observation does not claim a ticket, send a message or change Linear.

Run the first watcher as the verified orchestrator and the second as the
verified planner. A single lead holding both roles may combine the flags.
An unplaced process cannot exercise either role. Keep the orchestrator's
fleet ledger on the same host as its drain records.

```bash
ix-board lead recover --program SWM --watch --replenish
ix-board lead recover --program SWM --watch --activate-projects
```

`--enforce` enables verified wakes independently. Replenishment itself only
appends to scope and publishes a change. It does not prompt the lead. A
lane-specific watcher can replenish that lane only. Project activation
requires program-wide operation.

A grant skips blocked tickets and can assign later independent items. Only
unclaimed, unstarted coding-ready leaves in Started projects qualify. The
watcher preserves existing work, checks other scopes and consumes each
ticket once per approval. Clearing a scope does not reissue its spent
tickets. Exhaustion produces one planner alert per grant. A combined
planner and orchestrator sees the exception locally. An unconfirmed
notification needs investigation before manual redelivery.

## Revoke and investigate

```bash
ix-board program revoke-queue SWM core
ix-board program revoke-start SWM PROJECT_UUID
```

Revoking a queue leaves current lane assignments intact. Approve a new list
to change ordering or supply. Check a claimed project directly in Linear
before replacing its grant. A claim is recorded before sending the mutation.
A timeout leaves the grant claimed to prevent an automatic second attempt.
Revocation cannot recall an in-flight write. After a verified start the
watcher removes the grant. Later pauses remain in force.

To release the coordinator address of an observation-only program, run
`ix-board program set SWM --clear-coordinator`. The edit requires the
coordinator guard to be off and preserves roster separation.
