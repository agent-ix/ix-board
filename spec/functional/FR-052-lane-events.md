---
id: FR-052
title: Collect agent-emitted lane activity locally
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-049"
    type: extends
---
# FR-052: Collect agent-emitted lane activity locally

## Description

The CLI SHALL normalize agent hooks into a versioned local event stream and
collect that stream and session-bound Codex rollouts into node_exporter metrics.
The shared event contract is owned by `src/lane_event/model.rs`; both the spool
writer and collector SHALL use that type. The wire schema and metric semantics
are defined in [Lane events](../reference/lane-events.md).

## Acceptance Criteria

The criteria cover the hook path, durable collection, and cadence integration.

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-052-AC-1 | The emitter normalizes every supported hook and Codex notify kind, records malformed payloads as unparsed, and exits zero without network access. | Test |
| FR-052-AC-2 | The emitter appends one JSON line using O_APPEND, serializes rotation, and caps retained spool files. | Test |
| FR-052-AC-3 | The collector publishes exact per-lane event, token, turn, tool and open-turn metrics, attributing rollouts only by recorded session identity. | Test |
| FR-052-AC-4 | Collection checkpoints counters with offsets, resumes without recounting, tolerates garbled and partial lines, bounds each pass, and follows renamed or truncated files. | Test |
| FR-052-AC-5 | Cadence accepts a lane_events job invoking lane-events collect and records its outcome. | Test |

## Dependencies

Local writable storage, the host's HOME, an explicit lane environment binding,
and a configured node_exporter textfile path. Linux, WSL and macOS use the same
Unix append, lock, inode and atomic-rename operations.
