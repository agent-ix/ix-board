# Fleet state replay fixtures

These are minimal projections of the 2026-11-30 observations. Session identifiers, request IDs,
workspace paths and user content are redacted. Pane captures retain only the status region that
decides the case. The source shapes remain producer-shaped so the contract adapters run in replay.

`cases.json` binds each lane to its rollout segment, pane tail, ix-build status rows, relay events,
and expected class/reason. `open-turn.jsonl` and `closed-turn.jsonl` preserve the observed Codex
turn lifecycle while replacing identifiers and unrelated records. The owner-mismatch fixture
preserves the historical failure shape: a request exists, but its ticket label does not identify
the lane.

`live-acceptance/*.case.json` contains redacted projections of the observed SWM-645 rows and
expected classes. The replay test feeds them through the same `LaneEvidence` and `lane_state`
path as the captured corpus. The Claude scheduler-design transcript keeps only timestamps and
record types; the Terra build replay reuses the lane-address ix-build contract fixture.
