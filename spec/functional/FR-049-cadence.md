---
id: FR-049
title: Run recurring program jobs from a persistent cadence ledger
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-039"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-024"
    type: depends_on
---
# FR-049: Run recurring program jobs from a persistent cadence ledger

## Description

`ix-board cadence due --program P` SHALL read a configured cadence
manifest and the existing fleet ledger, and report every matching job as due,
overdue, or not due. A job without a successful or failed run record is due
immediately. A job is due when its interval has elapsed since its last
completed run, and overdue when at least one additional interval has elapsed.
The command exits 0 when no job is due, 1 when at least one job is due, and 2
when at least one job is overdue. `--alert` SHALL mark the report when the
configured cadence checker is missing or due/overdue. It sends nothing. That job
is the manifest entry whose id is `cadence-checker`.

`ix-board cadence run <job>` SHALL run exactly the argv sequence declared by
the matching manifest job, without a shell, and SHALL persist the start time,
completion time and outcome in the existing fleet ledger whether the command
succeeds or fails. A snapshot job MAY declare `after_success`.

Cadence sends no relay message. A failed run is pulled, not pushed: the newest failed
run of a job (`cadence_job_run` outcome `failed`) appears in `fleet tick` as a
`cadence_failed` defect and a `fix_source` action ([FR-038](./FR-038-fleet-tick.md)).
The minder or program manager reads stored snapshot defects through `retro delta`
and job outcomes through `cadence due` and `fleet tick`.

When declared, `after_success` SHALL be exactly a `retro delta --config <file>`
or `retro delta --program <P>` argv. Cadence SHALL run the follow-up only
after the snapshot exits successfully. A failed follow-up SHALL make the cadence
run fail. Supported job kinds are `retro_snapshot`, `fleet_tick`, `hygiene` and
`host_check`. A `host_check` job SHALL use exactly the argv `["host", "check"]` and run on the
machine where cadence is invoked. Jobs are configured
by registered program and declare a stable job id, positive interval, kind, argv
sequence and owner role. The cadence loader SHALL reject an invalid or
ambiguous manifest entry before execution. A job's ledger team key is the lower-case name of its registered program in the program registry
([FR-019](FR-019-program-scope-check.md)); a manifest job that still carries `team` is refused
with an error naming the registry. Cadence does not start a host scheduler. A separate installer stages rendered launchd units.

## Configuration

First `cadence due --program QSL` on each host generates three local
jobs without extra flags: `retro-qsl` (1800 seconds), `cadence-checker` (host
check, 300 seconds), and `hygiene-check` (300 seconds, running `hygiene clean --apply`). The checker host check
also records the scheduler heartbeat. Hygiene uses the local identity when
`--host` is omitted. Cadence accepts `hygiene check` (never with `--apply`) and
`hygiene clean`, with or without `--apply`, which removes only targets proven idle by complete
process evidence; existing `scope hygiene` jobs remain supported. Each host has its
own manifest and ledger. A failed check still records its outcome and time;
cadence freshness is distinct from check health.

Existing manifests are preserved. To adopt the new defaults, move an existing
manifest to an operator-selected backup path, then run `due` again.

The cadence manifest is JSON, selected by `IX_BOARD_CADENCE_MANIFEST` or the
default `cadence.json` in ix-board's user configuration directory. Its job
entries use `program`, `id`, `interval_secs`, `kind`, `command`, and
`owner_role`. A snapshot job may also name an `after_success` argv for its
stored delta. A manifest with an `alert_recipient` key is refused. `command` is an
argv array; shell expansion is not performed. The manifest is shared configuration
and is not stored in the fleet ledger. A job `id` is 1 through 145 bytes and
uses ASCII letters, digits, `-`, `_`, `.`, `:`, or `/`. This keeps the full
`plan.controller` caller label and job ID within the 160-byte caller-label limit.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-049-AC-1 | Due exits 0 with no due jobs, 1 with a due job, and 2 with an overdue job; an absent run is due and exactly one interval elapsed is due rather than overdue. | Test |
| FR-049-AC-2 | A completed run's outcome and timestamps survive reopening the fleet ledger, and a stopped job becomes overdue as its recorded completion ages. | Test |
| FR-049-AC-3 | A run executes the declared argv without shell interpretation and records both success and failure outcomes. | Test |
| FR-049-AC-4 | Program/team selection, unknown jobs, duplicate jobs, invalid intervals, malformed manifest fields, and job IDs outside 1–145 safe caller-label bytes are handled deterministically before running a job. | Test |
| FR-049-AC-5 | `--alert` marks the report only when the configured cadence checker job is missing or due/overdue. | Test |
| FR-049-AC-6 | Cadence uses the existing fleet ledger and does not create a scheduler or write state into a repository. | Test |
| FR-049-AC-7 | A valid snapshot job runs its configured delta only after snapshot success; snapshot failure skips the delta, and a delta failure is recorded as a failed cadence run. A delta argv other than `retro delta --config <file>` or `retro delta --program <P>` is refused before the snapshot runs. Cadence tests cover both failure transitions. | Test |
| FR-049-AC-8 | First `cadence due` without an explicit or environment manifest creates a default 30-minute retro snapshot job for the requested program, `retro snapshot --program <P>`, followed by `retro delta --program <P>`; reruns are byte-for-byte no-ops and existing manifests are never replaced. | Test |
| FR-049-AC-9 | A host-check job accepts only `host check`, runs that argv as a child without shell expansion, and records its success or failure in the cadence ledger. | Test |
| FR-049-AC-10 | Default generation adds a 300-second local host-check heartbeat and a 300-second local `hygiene clean --apply` job (id `hygiene-check`). The job runs without host flags using local identity; cadence rejects `hygiene check --apply`. Existing manifests remain unchanged. | Test |
| FR-049-AC-12 | The launchd installer renders four templates using HOME and the detected host label, supports host/binary/output directory overrides and program selection, escapes XML values, and stages units without loading them. Equal existing files are unchanged; differing files are refused unless --force is set. Installation reports each outcome. | Test |
| FR-049-AC-11 | `cadence due --alert` reports the alert in its output without starting any transport, and a manifest that names an `alert_recipient` is refused. | Test |
| FR-049-AC-13 | A cadence job names only its registered `program`; loading the manifest sets each job's ledger team key to the lower-case registered program name, whatever the program's `linear_team`, and the ledger keys runs by program, that key and job id, so runs recorded under the lower-case name stay current. A job with `team` or an unregistered program is refused before any job runs. `cadence due` takes `--program` only, and generated retro jobs use `--program`. | Test |
| FR-049-AC-14 | A hygiene job accepts `hygiene clean` with or without `--apply`, and still refuses `hygiene check --apply`. | Test |
| FR-049-AC-15 | A hygiene job whose command is `hygiene check` or `hygiene clean` records a run that exits 0 or 1 as succeeded, because exit 1 reports findings (an orphan build process, a prunable worktree) and not a failed run; exit 2, exit 3 and a signal record a failed run, and every other job kind records any nonzero exit as failed. | Test |

## Deployment

The templates under `deploy/` invoke the
Rust CLI directly; no script or shell loop is needed. They schedule CHECK
only and never delete targets. Install the binary at `~/.local/bin/ix-board`
on each host. Ensure non-login PATH contains `gh` and any source
tools required by retro. Supply host identity and telemetry through the host's
existing ix-board setup. Never copy credential values into unit files.

On macOS, run `ix-board-install-launchd --program QSL`. The
installer renders `deploy/launchd/*.plist.in` into `~/Library/LaunchAgents/`,
using `HOME` and `IX_BOARD_HOST` (or the local hostname). Override `--host`,
`--binary` or `--output-dir` when needed. It creates the log directory but does
not load jobs. Bootstrap each rendered plist into `gui/<uid>`. There are separate 30-minute snapshot,
5-minute host-check and hygiene-check jobs, plus a one-minute `due`
checker without `--alert`.
Use `launchctl bootout` / `bootstrap` on one job to demonstrate aging
without altering ledger timestamps; a job is overdue after two full intervals.
On Linux, copy `deploy/systemd-user/` contents to `~/.config/systemd/user/`.
Run `systemctl --user daemon-reload`, then enable and start
`ix-board-cadence@cadence-checker.timer`,
`ix-board-cadence@hygiene-check.timer`, and `ix-board-cadence-due.timer`.
Run the snapshot timer only on the program's snapshot host; the included
`ix-board-cadence@retro-qsl.timer.d/interval.conf` sets it to 30 minutes.
The instance service executes `cadence run %i`; the due service preserves
the CLI's 0/1/2 freshness results as normal service outcomes. Inspect job
failures separately with `systemctl --user status` and the ledger. User
timers require a persistent user manager (login lingering or an active login).

For an overdue drill, stop one check timer, wait until two intervals have
elapsed since its last completed run, observe `due` exit 2 naming it, and
restart the timer. Do not backdate ledger records. After 24 hours rerun
`ix-board cadence due --program QSL --json` on every host and retain
the output and exit status. Exit 1 can occur between a job becoming due and
its scheduler starting it; exit 2 means overdue and needs investigation.

## Dependencies

- [FR-039](./FR-039-fleet-ledger.md) provides the persistent SQLite ledger and
  its single-writer discipline.
- [FR-024](./FR-024-retro-snapshot.md) defines scheduled retro snapshots.

## References

- SWM-325, “ix-board cadence: due/overdue check, ledger and run for recurring program jobs” (Linear).
