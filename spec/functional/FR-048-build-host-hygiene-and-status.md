---
id: FR-048
title: Report build-host hygiene and admission status
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-043"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-041"
    type: depends_on
---
# FR-048: Report build-host hygiene and admission status

## Description

The `ix-board hygiene check` and `ix-board hygiene clean` commands SHALL inspect build-host disk
and worktree hygiene using explicit host policy and process evidence. The `ix-board build status`
command SHALL report comparable load, memory, swap, ix-build queue, and active lease data for
all configured hosts and apply each host's admission policy. Running-agent build detection SHALL
use ix-build lease evidence instead of identifying a shell wrapper by its name.

## Behavior

- **Host policy.** Disk free-space floors, worktree roots and clean idle age are configuration
  fields. The default fleet policy uses 100 GiB for every host; per-host floors are configured explicitly. Policy values
  are not embedded in check or clean logic.
- **Check.** `hygiene check --host H` reports free bytes and floor, target directories in worktrees,
  worktree age, active process use, prune status and orphan processes. Exit status is stable:
  0 when all configured checks pass, 1 when policy findings exist, 2 when the host or a required
  source is unavailable, and 3 on Windows where this feature is unsupported.
- **Process use.** On Linux, cwd, cmdline, environment, file descriptors and memory maps determine
  whether a process uses a target directory. On macOS, lsof and proc_pidinfo-equivalent APIs provide
  the same evidence. Incomplete process evidence is reported as unknown and is never treated as
  unused. Windows is unsupported.
  Unprivileged inspection reconciles `lsof` paths and `ps` commands for the invoking
  user's sampled live PIDs. Build environments are required for cargo/rustc processes.
  On Linux, processes the user cannot inspect (non-dumpable or credential-changed helpers whose
  `/proc/<pid>/cwd` is unreadable, and exited processes) fall outside that scope like other
  users' processes; the report counts them as `uninspectable`, and a build-command process is
  never excluded.
  lsof warnings that it could not stat a mount are tolerated when the mount is disjoint from the
  hygiene root; the report counts them as `lsof_unstatable_mounts`.
  A process in another mount namespace whose mounts cannot reach a protected root (a container
  without a bind mount of it) is likewise out of scope and counted as `foreign_namespace`.
  The report labels this evidence `current_user`; cleanup requires targets and
  containing worktrees owned by that user, in a root reserved for that account.
- **Clean.** `hygiene clean --host H` is a dry run unless `--apply` is passed. Apply also prunes the git records of worktrees whose directories are gone (`git worktree prune`), so they do not fail the check forever. A target directory
  is eligible only if it is older than configured idle age, belongs to a worktree, is not in use by
  any process, and is not under a source, `.git`, `dev_bak`, or `dev_archive` path. Apply removes
  only eligible target directories. The decision logic accepts an injected process table.
- **Mount safety.** Hygiene reads the host mount table before scanning or cleaning. Worktrees and
  targets on a different filesystem from the configured worktree root are excluded, and a target
  containing a nested mount point is reported as ineligible and is never counted or removed across
  that boundary. An unreadable mount table makes the affected result unknown and prevents cleanup.
- **Build status.** The all-host table reports one-minute load per core, memory and swap use,
  the `ix_build_queue_depth_by_reason` total, `ix_build_running` leases and an eligibility verdict.
  Metrics for the local host come from the Prometheus federate endpoint derived from the configured
  Prometheus API base, selecting only the needed series; `build status --metrics-url` and
  `agents --lease-metrics-url` accept a raw text exposition URL. Memory is read from the Linux
  node-exporter names or the macOS names (available = free + inactive + purgeable; swap free =
  swap total - swap used).
- **Admission policy.** The policy comes from ix-build's own series: raw one-minute load must be
  below `ix_build_policy_maximum_load` and `ix_build_units_used` below `ix_build_units_capacity`.
  Capacity is measured in units, not running leases, because leases consume differing units.
  A host with missing or stale evidence, or an unset (zero) policy value, is Unknown. The
  `[hygiene.hosts.<host>]` keys `max_load1` and `heavy_gate_slots` were removed and are refused;
  only the per-host disk floor remains. `build status --policy` stays as an explicit override.
- **Lease detection.** Agent activity reports a build as active when the current owner has a
  running ix-build lease. The process name or command text `ix-build.sh` does not establish
  a lease.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-048-AC-1 | Host policy values control the free-space result; a fixture below its configured floor yields exit status 1 and a fixture above the floor yields 0. | Test |
| FR-048-AC-2 | Linux process evidence considers cwd, cmdline, environment, file descriptors and maps; a process reference to a target marks it in use, and incomplete evidence is unknown. | Test |
| FR-048-AC-3 | macOS process inspection reports process use through the platform source; unsupported Windows reports status 3. | Test |
| FR-048-AC-4 | Check reports target worktrees, prunable worktrees and orphan processes deterministically. | Test |
| FR-048-AC-5 | Clean is dry-run by default, removes only eligible idle targets under `--apply`, and preserves active targets, source, `.git`, `dev_bak` and `dev_archive`. | Test |
| FR-048-AC-6 | An injected process table produces the same cleanup decisions independent of the host's live process list. | Test |
| FR-048-AC-7 | Build status parses Prometheus text exposition (the current ix-build series) and reports per-host load per core, memory, swap, queue depth and running leases in one deterministic table. | Test |
| FR-048-AC-8 | Eligibility uses the policy override when one is given, else the ix-build policy series; missing or stale telemetry is Unknown; with an override of 8 load and one lease, a host is eligible only when no heavy gate is running and system load is below 8. | Test |
| FR-048-AC-9 | Agent activity recognizes ix-build ownership from lease evidence and does not infer it from `ix-build.sh` command text. | Test |
| FR-048-AC-10 | An injected mount table proves hygiene ignores worktrees on an unexpected filesystem and refuses to scan or clean a target containing a nested mount point; unreadable mount evidence prevents cleanup. | Test |
| FR-048-AC-11 | Target discovery includes worktree targets at depths one through three under the configured root, deterministically, without following symlinks, traversing backups, or crossing filesystem boundaries; directories without a containing worktree are excluded. | Test |
| FR-048-AC-12 | Unprivileged lsof and ps reconcile cwd evidence for the invoking user's live processes on macOS and Linux. A missing live process cwd, failed inventory, or missing build environment leaves evidence incomplete; exited processes do not. Cleanup is restricted to worktrees owned by that user, preserves live references, and rechecks process evidence and the configured idle age (default one hour) before applying. | Test |
| FR-048-AC-13 | Both --root and hygiene.worktree_root accept any directory name, including a flat clone layout. Targets directly below Git clones or worktrees are discovered through depth three under that root, including grouped checkouts; source subtrees and targets beyond the depth limit are preserved. | Test |
| FR-048-AC-14 | The host metrics URL is the Prometheus federate endpoint derived from the configured Prometheus API base, with one `match[]` selector for the ix-build and node-exporter memory series, one for idle CPU and one for root filesystem space, narrowed to the host label when the label is plain. An invalid base is an error. | Test |
| FR-048-AC-15 | Settings that carry `hygiene.hosts.<host>.max_load1` or `heavy_gate_slots` are refused with a message naming the key and the ix-build series that replaced it; no compatibility reading remains. | Test |
| FR-048-AC-16 | The parser reads `ix_build_running`, the sum of `ix_build_queue_depth_by_reason`, `ix_build_owner_running` owners, `ix_build_units_used`, `ix_build_units_capacity` and `ix_build_policy_maximum_load`, and both Linux and macOS node-exporter memory names, from a fixture captured from real federate output. | Test |
| FR-048-AC-17 | Admission is Eligible when load is below `ix_build_policy_maximum_load` and `ix_build_units_used` is below `ix_build_units_capacity`, Ineligible when either limit is reached, and Unknown when a series is missing, unset (zero) or stale. | Test |
| FR-048-AC-18 | On Linux, a sampled same-user process whose `/proc/<pid>/cwd` link cannot be read (permission denied) or no longer exists (not found) is outside the `current_user` evidence scope and is excluded from the table, and its count is reported as `uninspectable`. A process running a build command, whose command is unknown, or whose command line names a relative path or a path under the hygiene root (or, for host check, the development directory) is never excluded; any other read failure, or a readable cwd missing from lsof, leaves the evidence incomplete. | Test |
| FR-048-AC-19 | Prometheus reads (the host-check federate read, `build status`, `agents` lease reads and every Prometheus API query) go through one bounded text GET. On macOS it runs `/usr/bin/curl` as a child process without a shell, with `-q` first (so no `.curlrc` applies), then `-sS --max-time --max-redirs 0 --proto =http,https --max-filesize`, `-w` to read the status code, and the URL after `--`, and a capped stdout read, because Local Network privacy blocks LAN requests from an unbundled executable run by a LaunchAgent; a non-zero exit renders as `metrics request failed: curl exit N: <first stderr line>`. On both transports only a 2xx status is accepted; a redirect or other status is an error (`prometheus: HTTP <status>` for the API client), and a URL carrying userinfo is refused. Other platforms use the in-process client. | Test |
| FR-048-AC-20 | The launchd templates' `PATH` includes `/usr/sbin:/sbin` so `lsof` resolves from a launchd job. | Test |
| FR-048-AC-21 | lsof standard error keeps process evidence complete only when every non-empty line is `lsof: WARNING: can't stat() <fstype> file system <path>` or the `Output information may be incomplete.` continuation and every warned absolute `<path>`, after lexical resolution of `.` and `..` (and the protected roots likewise), is disjoint from every protected root (neither under a root nor an ancestor of one). Any other line, or a warned mount overlapping a root, leaves the evidence incomplete. The tolerated mounts are reported as `lsof_unstatable_mounts`. | Test |
| FR-048-AC-22 | `hygiene clean --apply` runs `git worktree prune` in a repository under the root only when every one of its prunable worktree records is under the root on a safe mount (git prunes the whole repository, so a repository with any out-of-scope or unsafe record is skipped and its in-scope records stay reported), only when the root mount is safe, and reports each removed record as `pruned <path>`; only administrative records of missing directories are removed, never branches or objects. `hygiene check` and a dry-run `clean` stay read-only, and the exit code reflects the records that remain. | Test |
| FR-048-AC-23 | On Linux, a sampled same-user process is outside the `current_user` evidence scope, and counted as `foreign_namespace`, only when it is not a build command, its command line names no relative or protected-root path, its mount namespace differs from the checking process's, and its readable mountinfo exposes no protected location, its working directory and root directory are on no device holding a protected root, and nothing is excluded on an unreadable step. Protected locations are the filesystem path of the mount covering each root plus every host mount whose mount point lies under a root (bind mounts and subvolumes on the same device included); a mount exposes one when it is on that device with a filesystem root under or above it, or when an overlay or `fuse.fuse-overlayfs` mount has a `lowerdir`, `upperdir` or `workdir` under or above a protected host path (or no parsable directory). Rows whose root is not a path (namespace-file binds such as `net:[…]`) are skipped. A container whose root filesystem is on the same disk as a protected root therefore stays in scope, which is accepted. An unreadable or ambiguous step keeps the process in scope and the evidence incomplete. | Test |
| FR-048-AC-24 | Target discovery is bounded by a configured deadline (`[hygiene] discovery_timeout_secs`, default 60) and a configured memory bound on retained path bytes (`discovery_max_bytes`, default 64 MiB), not by an entry count. A breach reports `discovery_incomplete` naming the bound, and `clean --apply` then removes nothing. | Test |
| FR-048-AC-25 | `hygiene check --json` reports `cleanup_job`: whether a local cadence job of kind `hygiene` is configured, its id and interval, the last recorded run time and outcome, and `overdue`, true when there is no recorded run or the last one is older than twice the interval. | Test |
| FR-048-AC-26 | Hygiene also cleans the directories ix-build keeps its cargo targets in, one level below `hygiene.build_target_root` (by default the `target_root` of the ix-build policy file) and named `<worktree>-<16 hex>-<16 hex>` as ix-build names its output, with the same idle age, owner, filesystem and live-process checks: a directory that any process names by cwd, command, environment, open file or mapping is in use. | Test |

## Traceability

SWM-326, SWM-328 and SWM-334.

## Dependencies

- FR-043 provides the agent activity and evidence model extended by lease-aware build detection.
- FR-041 provides shared workspace and host configuration conventions used by the host commands.
