# Host check and monitoring command map

Run `ix-board host check` on each host. It takes no flags, uses that host's
non-login process environment, and returns 0 only when authentication, ix-build
telemetry, admission policy, and process inspection all pass. It emits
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
    "team": "qsl",
    "id": "host-check",
    "interval_secs": 300,
    "kind": "host_check",
    "command": ["host", "check"],
    "owner_role": "minder"
  }]
}
```

The job runs wherever `ix-board cadence run host-check` runs. Install the same
cadence manifest and scheduler on each machine. Configure `IX_BOARD_HOST` when
the local Herdr server identity is not discoverable, and configure
`IX_PROMETHEUS_URL` (or `[fleet].prometheus_url`) plus
`[hygiene.hosts.<host>]` policy for ix-build capacity.

## `_lead-bin` script disposition

| Script | ix-board command or cadence job | Disposition |
| --- | --- | --- |
| `host-probe.sh` | `host check` / cadence `host_check` | Replaced by the local per-host report. |
| `host-watch.sh` | `fleet status` and cadence `fleet_tick` | Use structured host/lane coverage and the fleet ledger. |
| `hosts-status.sh` | `build status --metrics-url <url>` | Use the all-configured-host capacity table. |
| `lane-status.sh` | `build status --metrics-url <url>` and `agents <TEAM>` | Split host metrics from evidence-backed lane verdicts. |
| `status-qsl.sh` | `agents QSL` | Read the QSL lane state directly; the legacy relay status-request wrapper is delete. |
| `monitor.sh` | cadence `host_check` and `fleet_tick`; `agents QSL`; `next --team QSL`; `reconcile <project>` | Replace its host, lane, ready-queue and PR views with their structured ix-board reads. |
| `watchdog.sh` | scheduled `cadence due --program <P> --team <T> --manifest <file>` | Use due/overdue status from the persistent cadence ledger. |
| `plan-check.sh` | `focus status`, `next --team QSL`, `reconcile <project>` | Run only the structured views needed for the plan. |
| `rss-watch.sh` | `host check` | Delete the polling/kill script; host check reports suspicious quire/quoin/rg working directories without killing processes. |
| `defect-rate.sh` | `retro eval --config <file>` | Use configured retro metrics and evidence sources. |
| `probe-linux.sh` | `host check` / cadence `host_check` | Replaced by the same host-local command on Linux, macOS and WSL. |

`status-qsl.sh` is a thin wrapper with no independent host or lane analysis and
is marked for deletion after the `agents QSL` view is adopted.

## Check ix-build rollout compatibility

Run these commands from the ix-board checkout before rolling out an ix-build
upgrade. `status` already emits JSON; it has no `--json` option.

```sh
ix-build status > /tmp/ix-build-status.json
ix-build error-codes > /tmp/ix-build-codes.json
IX_BOARD_BUILD_STATUS=/tmp/ix-build-status.json \
IX_BOARD_BUILD_CODES=/tmp/ix-build-codes.json \
ix-build run --class point -- cargo test -j 4 --test build_compat \
  installed_ix_build_status_and_codes_are_compatible -- --ignored --test-threads=4
```

The gate decodes every request, event and metric through the shared ix-build
wire types. It rejects unknown failure codes, malformed projected fields, and
JSON field paths or value types absent from the recorded envelope. Review new
producer fields and refresh the recorded sample before accepting a changed
envelope. For record validation only, the gate clears the captured pruning
counter in a copy. Production reports still classify pruned history as
unavailable. Ordinary
reads keep future failure codes available as `unknown_code` counts with their
raw spellings.

The committed sample records ix-build 0.2.0, commit
`342a333abe9ecd11f6eba6f71ae32215e3936c9b`, captured on 2026-11-29 UTC.
Host, owner and home-path values are anonymized. The sample retains each
code/state combination and every observed field/type shape. This checkout pins the
shared wire reader to dev-tools v0.3.10. The regular fixture gate is:

```sh
ix-build run --class point -- cargo test -j 4 --test build_compat -- --test-threads=4
```

Worker collection permits 8 GiB of aggregate file reads across a batch of up to
128 sessions. This covers one 64 MiB transcript per lane; the former 256 MiB
budget could run out after four large transcripts. Record, transcript, worker,
output and 55-second collection limits still produce explicit incomplete
results when reached. Reads stream one bounded transcript at a time.
