---
id: FR-087
title: Produce a recurring improvement round, store it, and check the earlier round's effects
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-086"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-085"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-083"
    type: depends_on
provenance:
  source: SWM-1079
---
# FR-087: Produce a recurring improvement round, store it, and check the earlier round's effects

## Description

`ix-board flow round --program <P> --store <FILE> [--record] [sources of flow batch-report]` SHALL compute one improvement round of the program: its measures by risk level with the change since the previous stored round, its logjams, what was re-planned since the previous round, proposals to change a rule with the figures behind each, and whether each earlier proposal or re-plan helped. With `--record` it appends the round as one JSON line to the store; without it the command only prints. Every step is a plain command: nothing schedules a round and nothing edits a rule.

## Behavior

### Record

The round is a `flow-round/1` object ([FR-092](./FR-092-stalls-and-interventions.md) adds `stalls[]` as `flow-round/2` and records each intervention and verdict as an event of the factory log; the intervention model is this one):

| Field | Meaning |
|-------|---------|
| `format` | `flow-round/1` |
| `program` | the program |
| `number` | 1 for the first round, else the previous stored round's number plus 1 |
| `at` | RFC 3339 time of the round |
| `previous_round` | the previous round's number, absent for the first round |
| `measures[]` | one row per risk level the plan records, and `not recorded` for tickets with none: `level`, `finished` (finished tickets), and `time_seconds`, `builds`, `review_rounds`, `findings`, each `{figure, delta?}` |
| `logjams[]` | tickets and states with the longest waiting time: `ticket`, `state`, `waiting_seconds` (at most 5, longest first) |
| `replanned[]` | batches added, removed or changed since the previous round: `id`, `batch`, `change` (`added`, `removed`, `changed`), `detail`, `target` |
| `rule_changes[]` | proposals: `id`, `rule`, `proposal`, `evidence[]` (`measure`, `value`), `target` |
| `interventions[]` | the intervention made at this round, at most one: `id`, `action`, `owner`, `target`, `expected_fall` |
| `effects[]` | one per earlier proposal, re-plan or intervention not yet judged: `item`, `from_round`, `kind` (`rule_change`, `replan`, `intervention`), `target`, `now`, `samples`, `minimum`, `verdict` |
| `effects_note` | a sentence that says whether there was an earlier round to check |
| `plan[]` | the plan's batches as of this round: `name`, `state`, `members[]`, `level` |
| `finished_tickets[]` | the tickets finished as of this round |
| `unavailable[]` | sources named and not read |

A measure `figure` is the batch-report `Figure` of a mean `{samples, mean}` over the finished tickets of the level that have it recorded, or `not_recorded` with the reason; it is never zero when unknown. The measures are `time_seconds`, `builds`, `review_rounds` and `findings` and lower is better. `delta` is the mean minus the previous stored round's mean of the same level and measure, present when both are recorded. A `target` is `{measure, risk_level, baseline}`, the measure the item aims at, the level it is judged at, and the figure of that measure when the item was made.

### Store

The store is a JSON-lines file; each line is one round. Reading it refuses, with exit status 4, a line that is a round of another program. A missing file is an empty store. The next round reads the last line for `number`, `plan` and the deltas, and every line for the items it judges. A line that is not a round is an error with its line number. `--record` appends; nothing rewrites a line.

### Effects

An earlier item is judged by the tickets finished since its round (not in that round's `finished_tickets`) at its target's risk level. `samples` counts those tickets that have the measure recorded, not all that finished. The verdict is `no_baseline` when the item's baseline was not recorded when it was made; otherwise `not_yet_measurable` when `samples` is below `MIN_SAMPLES` (3) or the new figure is not recorded; otherwise `helped` when the new mean is below the baseline mean and `did_not` when it is not. An item judged `helped`, `did_not` or `no_baseline` is not judged again; a `not_yet_measurable` one is judged again by the next round. The first round has no earlier round: `effects` is empty and `effects_note` says every effect is not yet measurable.

### Intervention

`--intervene <ACTION> --owner <WHO> --measure <M> --level <L> --expect-fall <N>` makes one intervention at the round. The round stores the action, the owner, and a `target` whose baseline is the measure's figure at that level in this round, with `expected_fall`, the fall in the mean the change is expected to bring. The flags are all required together; a blank action, owner or level, a level or measure with no recorded baseline, or an expected fall that is not above zero, is refused with the exit status of a store error. A later round judges it by [Effects](#effects) with one difference: it is `helped` when the baseline mean minus the new mean is at least `expected_fall`, `did_not` when it is less. While fewer than `MIN_SAMPLES` finished tickets have the figure, the verdict is `not_yet_measurable`, which the printed round shows as `insufficient evidence`, and a later round judges it again.

### Proposals

A round makes at most two proposals. (1) When some ticket waited in a waiting state, it proposes shortening or giving an owner to the longest wait (the first logjam), aimed at `time_seconds` at the risk level with the highest mean time, with the wait's seconds and that mean as evidence. (2) When a risk level's mean `review_rounds` is at least `REVIEW_ROUNDS_FLAG` (2.0), it proposes tightening what a change at that level must show before review, aimed at `review_rounds` there, with that mean and the level's mean findings (when recorded) as evidence. Each proposal's baseline is the target figure now.

A rule-change proposal carries evidence: at least one `{measure, value}` naming the measure it was drawn from and its figure. A proposal with no evidence is refused with the exit status of a store error and is never printed or stored. Proposals only propose: nothing here edits a rule.

### Exit status

A source the caller names is read; one the caller leaves out takes the default of [FR-087-AC-8](#acceptance-criteria). A ticket is finished by [FR-087-AC-7](#acceptance-criteria), so a change merged outside the plan counts.

A round always reads the tracker, for the pull requests attached to each ticket ([FR-084](./FR-084-flow-ticket-report.md)) and its review records, so the tracker is a source it names whether or not `--reviews` is given. 0 when every source named was read; 1 when one was not; 3 when the program is unknown; 4 when the store cannot be read or written or holds a malformed line, or a proposal has no evidence.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-087-AC-1 | The first round has number 1, no `previous_round`, no effects, and an `effects_note` saying effects are not yet measurable. | Test |
| FR-087-AC-2 | A later round reports each earlier item of the store as `helped`, `did_not`, `not_yet_measurable` or `no_baseline` against its target's baseline; it counts only tickets with the measure recorded, is `not_yet_measurable` below `MIN_SAMPLES`, is `no_baseline` when none was recorded, and does not judge a `helped`, `did_not` or `no_baseline` item again. | Test |
| FR-087-AC-3 | A rule-change proposal with no evidence is refused and never stored. | Test |
| FR-087-AC-4 | A round appended with `--record` reads back as the same value, and the next round numbers from the last line; without `--record` nothing is written, and a store holding a round of another program is refused. | Test |
| FR-087-AC-5 | Measures by risk level carry the delta against the previous round, logjams list the longest waits first, and a batch whose members or state changed is reported as re-planned. | Test |
| FR-087-AC-6 | `--json` carries the documented fields, including those of `measures`, `logjams`, `replanned`, `rule_changes`, `effects` and `plan`. | Test |
| FR-087-AC-7 | A ticket is finished when the plan holds its change in a final state or its stays in the factory log ([FR-088](./FR-088-factory-event-log.md)) reach a final state of the lifecycle: a change merged outside the plan stays Planned there and is still finished. | Test |
| FR-087-AC-8 | A source the caller leaves out is read from `[flow]` of the configuration file (`log`, `builds`, `tokens`, and `pack` for the change pack; `{program}` in a value is the program), else for `builds` and `tokens` from `~/.ix/ix-build/state/builds.jsonl` and `~/.local/state/ix-team-exporter/session-cost.json`; `builds` and `tokens` may each be one file or a list of files, one per host; a flag wins. A `[flow]` key that is not text (for `builds` and `tokens`, text or a list of text) is an error. | Test |
| FR-087-AC-9 | `[flow] hosts` lists SSH targets; before the round reads its sources, each host's `builds.jsonl` (`~/.ix/ix-build/state/` or, where that is absent, `~/.ix/locked-build/state/`) and live token state (`~/.local/state/ix-team-exporter/session-cost.json`) and expired token records (`session-cost.records.jsonl` beside it) are fetched over SSH into `~/.cache/ix-board/hosts/<host>/` and read as further `builds` and `tokens` files. A host that cannot be reached, or a file that cannot be fetched, is noted on stderr with the reason and the other files are still read; a token file that does not exist is absent, not a failed fetch, and is noted only when both token files are absent; a file not fetched in this round is never read from an earlier round's cache; a host name is an error unless it starts with a letter or digit and holds only letters, digits and `.`, `-`, `_`, `@` (so `user@host` is allowed; a port, an IPv6 address, `.` and `..` are not). A `--builds` flag leaves `builds` to the flags and a `--tokens` flag leaves `tokens` to the flags, so no host file of that kind is added; with both given no host is contacted. | Test |
| FR-087-AC-10 | An intervention records its action, owner, baseline and expected fall at one round; a later round judges it `helped` only when the mean fell by at least the expected fall, `did_not` otherwise, and `not_yet_measurable` (printed as insufficient evidence) below `MIN_SAMPLES`; an incomplete intervention is refused. | Test |

## Dependencies

- [FR-086](./FR-086-flow-measures.md), the per-ticket figures and working and waiting time.
- [FR-085](./FR-085-logjam-flags.md) and [FR-083](./FR-083-plan-project.md), the waits and the plan's batches.
