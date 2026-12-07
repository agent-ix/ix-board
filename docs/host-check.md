# Host check and monitoring command map

Run `ix-board host check` on each host. It takes no flags, uses that host's
non-login process environment, and returns 0 when authentication is ready,
ix-build telemetry is complete and admission is Eligible or Ineligible, process inspection is
complete, and no dev-directory process is found. Unknown admission, missing telemetry, failed
authentication and findings return 1. It emits
safe status labels and metrics only.

The stability section shows 1h/24h build outcomes and queue pressure.
Memory output has a fixed shape: sample/unknown counts, p50/p95 and maximum bytes.
Blocked-time sums retain known request contributions and report missing histories
and sampling gaps separately. Invalid records and unknown class/reason labels have
explicit counts, so partial evidence remains visible alongside healthy records.

A cadence manifest can run it locally:

```json
{
  "jobs": [{
    "program": "QSL",
    "id": "host-check",
    "interval_secs": 300,
    "kind": "host_check",
    "command": ["host", "check"],
    "owner_role": "minder"
  }, {
    "program": "QSL",
    "id": "hygiene-clean",
    "interval_secs": 3600,
    "kind": "hygiene",
    "command": ["hygiene", "clean", "--apply"],
    "owner_role": "minder"
  }]
}
```

`hygiene clean --apply` removes only `target/` directories proven idle by complete process
evidence. Use `hygiene check` instead for a report-only job.

The job runs wherever `ix-board cadence run host-check` runs. Install the same
cadence manifest and scheduler on each machine. Configure `IX_BOARD_HOST` when
the local Herdr server identity is not discoverable, and configure
`IX_PROMETHEUS_URL` (or `[fleet].prometheus_url`, the Prometheus API base) for ix-build capacity.
The command reads that Prometheus's `/federate` endpoint for this host and takes the admission
policy from ix-build's own series (`ix_build_policy_maximum_load`, `ix_build_units_used`,
`ix_build_units_capacity`); no per-host policy is configured.

## `_lead-bin` script disposition

| Script | ix-board command or cadence job | Disposition |
| --- | --- | --- |
| `host-probe.sh` | `host check` / cadence `host_check` | Replaced by the local per-host report. |
| `host-watch.sh` | `fleet status` and cadence `fleet_tick` | Use structured host/lane coverage and the fleet ledger. |
| `hosts-status.sh` | `build status --metrics-url <url>` | Use the all-configured-host capacity table. |
| `lane-status.sh` | `build status --metrics-url <url>` and `agents <TEAM>` | Split host metrics from evidence-backed lane verdicts. |
| `status-qsl.sh` | `agents QSL` | Read the QSL lane state directly; the legacy relay status-request wrapper is delete. |
| `monitor.sh` | cadence `host_check` and `fleet_tick`; `agents QSL`; `next --team QSL`; `reconcile <project>` | Replace its host, lane, ready-queue and PR views with their structured ix-board reads. |
| `watchdog.sh` | scheduled `cadence due --program <P> --manifest <file>` | Use due/overdue status from the persistent cadence ledger. |
| `plan-check.sh` | `focus status`, `next --team QSL`, `reconcile <project>` | Run only the structured views needed for the plan. |
| `rss-watch.sh` | `host check` | Delete the polling/kill script; host check reports suspicious quire/quoin/rg working directories without killing processes. |
| `defect-rate.sh` | `retro eval --config <file>` | Use configured retro metrics and evidence sources. |
| `probe-linux.sh` | `host check` / cadence `host_check` | Replaced by the same host-local command on Linux, macOS and WSL. |

`status-qsl.sh` is a thin wrapper with no independent host or lane analysis and
is marked for deletion after the `agents QSL` view is adopted.

## Check ix-build rollout compatibility

Run the gate against the **candidate binary's real output before any host install**.
Capture from a scratch state/configuration so the check cannot change live leases
or holds. `status` already emits JSON; it has no `--json` option.

```sh
CANDIDATE=/absolute/path/to/candidate/ix-build
"$CANDIDATE" --state /tmp/candidate-ix-build-state \
  --config /tmp/candidate-ix-build-policy.json status > /tmp/ix-build-status.json
"$CANDIDATE" error-codes > /tmp/ix-build-codes.json
IX_BOARD_BUILD_STATUS=/tmp/ix-build-status.json \
IX_BOARD_BUILD_CODES=/tmp/ix-build-codes.json \
ix-build run --class point -- cargo test -j 4 --test build_compat \
  installed_ix_build_status_and_codes_are_compatible -- --ignored --nocapture --test-threads=4
```

Supply a valid scratch policy with a writable `target_root` and `disk_path`.
Also capture a queue hold using the same scratch paths and `queue pause`, then
run the gate with `IX_BOARD_BUILD_STATUS` pointing to that second capture.
Use representative retained requests/events when available, in addition to
scratch output; an empty queue cannot exercise request field compatibility.

Both production readers share the compatibility adapter and producer-owned
projections. The gate must parse consumed fields and validate identities,
lifecycles and timestamps. Numeric strings are accepted for numeric projection
fields and numeric request/event ids become strings. Unused lease, hold, policy
and telemetry records are opaque; their fields and future fields are reported
as `unknown_fields: N` plus ignored paths, never rejected. Unknown failure codes
remain diagnostic. Missing or malformed consumed evidence still fails the gate.
For semantic validation only, it clears pruning in a copy and excludes system
ledger events. Production reports retain pruning as an availability condition.

The original anonymized ix-build 0.2.0 sample (commit
`342a333abe9ecd11f6eba6f71ae32215e3936c9b`) remains. The additional status and
queue-hold captures come from the released dev-tools v0.3.11 binary (commit
`5858bd6708ee427d48a7c4ee4bd2b6b15841b79f`, embedded ix-build version 0.2.0,
dirty=false), captured on 2026-11-29 UTC against scratch state. The shared
wire dependency remains dev-tools v0.3.10; no dependency revision changed.
Run recorded regressions with:

```sh
ix-build run --class point -- cargo test -j 4 --test build_compat -- --test-threads=4
```

Worker collection permits 8 GiB of aggregate file reads across a batch of up to
128 sessions. This covers one 64 MiB transcript per lane; the former 256 MiB
budget could run out after four large transcripts. Record, transcript, worker,
output and 55-second collection limits still produce explicit incomplete
results when reached. Reads stream one bounded transcript at a time.
