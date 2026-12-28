---
type: reference
description: Inspect the observations that led to a recovery decision.
---
# Inspect mechanical transitions

Use `ix-board lead events` to see what changed before a lead stopped or resumed.
For sessions launched with `--require-halt`, its `halt_declarations` list
includes coordinator and delivery declarations, evidence decisions, and
missed or invalid declarations. The retention limit applies to events,
including repeated attempts. The stream records decisions and has no
dispatch authority.

Program-wide results also include `snapshot_judgements` from host-run
`flow snapshot --audit-program` and `flow check --audit` checks. Each
record gives verified program provenance, the facts, rule answer, evaluator
version and observation-only outcome. Audited trace extracts must identify the
same registered program. Stop declaration records and their final decision
retain bounded typed wake and handoff source facts; `cannot_decide` means a
source was unavailable, while `refuse` means the evidence was positively
insufficient. Both answers refuse Stop. Stop answers describe the gate
response. The later outcome stays
unknown until a native session or provider receipt establishes it.

## Decision points

| Record ID | Question | Input facts | Answers | Current decider |
|---|---|---|---|---|
| `stop_legitimacy` | Can the verified session end this assigned turn? | Verified assignment, open obligation, declaration evidence results, presence of a refusal and evidence availability | `allow`, `refuse`, `cannot_decide` | ix-board's deterministic `STOP_DECIDER` |
| `snapshot_divergence` | Does the observed subject break this declared rule? | The named pack and clause, typed facts and limit, evaluator witness or missing evidence | `holds`, `violation`, `cannot_decide` | FSL rule pack with ix-board's deterministic `SNAPSHOT_DECIDER` |

Each decider accepts a closed input and returns a closed answer. Its caller
owns the evidence reads, journal and effects. The Stop command refuses when
it cannot decide. A host snapshot records observations for review. The
journal distinguishes the computed answer, immediate action and any later
observed outcome. A decision record alone supplies no evidence of native
exit, reassignment or a provider change.

For example, inspect the latest 20 records for the replay lane.

```sh
ix-board lead events --program QSL --lane titan:QSL:replay --limit 20
```

The command reads Redis. It never probes a host, spends a claim or sends a
message. Omit `--lane` for program-wide results. Each list shows up to 25
entries by default. The limit accepts 1 to 100. Filtering examines the last
256 entries of each stream, so a quiet lane can have an empty result.

## Interpret the two lists

- `invalidations` records changes that warrant a check. A dispatch hint may
  arrive before a worker starts.
- `observations` records changed evidence sampled by recovery. Check the
  scope timestamp and observation time first. The newest entry may predate
  the current session.

The board reuses a shared tracker snapshot, cached GitHub facts and the
host's ix-build status. Missing PR or build evidence remains unknown.
A digest identifies an attempt without recording commands or raw worker
identifiers. Repeated identical observations produce no new entry. Each
program retains at most 4,096 observations for up to one day. Large records
over 16 KiB show a digest and a truncation flag.

## Read occupancy and build results

The panel uses `continuation.native_complete` with a matching session and scope
to display `occupied` and `slots`. A build can hold a ticket while consuming
zero worker slots. A fresh cached active build can suppress a duplicate
start for up to one minute on that session and assignment.

For a started ticket without a linked PR, a recent failed build can lead
to `CHECK_BUILD`. A successful result can lead to `CHECK_WORK`. Inspect the
result before taking action. Recovery checks the assignment, dependencies
and current worker activity again. A build completion cannot approve a merge.

See the [CLI reference](cli-reference.md) for the Stop and recovery controls.
