---
id: FR-050
title: Check host authentication and local build capacity
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-048"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-049"
    type: depends_on
---
# FR-050: Check host authentication and local build capacity

## Description

`ix-board host check` SHALL run without arguments as a deterministic local-host
check suitable for a cadence job. It SHALL report the host identity, GitHub and
Linear authentication health, the local build-host metrics available from
ix-build, and suspicious quire, quoin or ripgrep processes whose current
working directory is inside the user's `dev` directory. It SHALL never print
credential values. Its process status SHALL be 0 when authentication is ready, the telemetry
and process evidence are complete, no dev-directory process is found and
admission is Eligible or Ineligible, and 1 otherwise.

## Behavior

- The host label is resolved from, in order, `IX_BOARD_HOST`, `HERDR_SERVER`, the Herdr
  identity, the `HOSTNAME` variable and finally the operating-system node name, each reduced to
  its first dot-separated label and lowercased. The node name keeps the label available in a
  cadence or service context with no shell variables or Herdr session; an unresolved identity is
  an unknown finding.
- The check runs GitHub's authenticated status probe and validates the Linear
  API credential with a minimal authenticated request. Missing credentials,
  locked credential stores, HTTP 401 responses, failed probes, and commands
  absent from the non-login `PATH` have distinct stable statuses.
- Secret values and subprocess output that could contain secrets are discarded;
  only the stable status and safe source label are reported.
- Local capacity includes load per core, memory, swap, ix-build queue depth,
  running leases, and admission eligibility. Metrics come from the Prometheus federate endpoint
  derived from the configured Prometheus API base ([FR-048](./FR-048-build-host-hygiene-and-status.md)),
  and the policy from ix-build's own series. A host at capacity is Ineligible, a valid observation
  that does not fail the command. Missing telemetry is unknown and fails the command.
- The command accepts injected process, command, credential, HTTP, and metric
  evidence in tests; tests do not inspect live host state, use real credentials,
  or send notifications.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-050-AC-1 | The no-argument command reports the resolved host and stable GitHub and Linear auth states, returns 0 for healthy probes and 1 for failed or unknown checks, and does not print credential values. | Test |
| FR-050-AC-2 | Injected keyring-locked, missing-key, HTTP 401, command-failure and non-login-PATH evidence produces distinct findings without exposing subprocess output or secret values. | Test |
| FR-050-AC-3 | Local ix-build metrics report load per core, memory, swap, queue depth, running leases and admission eligibility; missing or stale required metrics fail the host check. | Test |
| FR-050-AC-4 | An injected process table reports quire, quoin or rg with cwd under `~/dev` and does not flag other commands or directories. | Test |
| FR-050-AC-5 | A cadence manifest accepts and runs the no-argument host-check job, recording its exit outcome. | Test |
| FR-050-AC-6 | The exit code is 0 when both authentication checks are ready, metrics are present, process evidence is complete, no dev-directory process is found and admission is Eligible or Ineligible; it is 1 for Unknown admission, missing metrics, failed authentication, incomplete process evidence or a dev-directory process. | Test |
| FR-050-AC-7 | The host label is the first non-empty candidate in the order `IX_BOARD_HOST`, `HERDR_SERVER`, Herdr identity, `HOSTNAME`, operating-system node name, trimmed and lowercased; the node name is used when no other source exists. | Test |
| FR-050-AC-8 | When telemetry cannot be read, the report carries the reason (unresolved host label, unconfigured Prometheus URL, fetch error or no series for the host) and the human output prints `build telemetry unavailable reason=<reason> admission=Unknown`. | Test |

## Traceability

SWM-343, SWM-328/334 and PLAT-1950 part 3.

## Dependencies

- [FR-048](./FR-048-build-host-hygiene-and-status.md) defines host process and
  ix-build evidence.
- [FR-049](./FR-049-cadence.md) defines recurring host-check jobs.
