---
id: FR-073
title: Check saved metric and trace snapshots against a declared rule pack
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1029
---
# FR-073: Check saved metric and trace snapshots against a declared rule pack

## Description

`ix-board flow snapshot` SHALL read saved Prometheus instant-query responses and nightly trace extracts as fact sources for the pack runner of [FR-071](./FR-071-flow-check.md), and report for each subject which rules of the pack hold, break or cannot be told. The optional audit also verifies the local files the coordinator extractor read. A live stream monitor is not part of it.

The pack decides every rule, limit, state and fact type. ix-board names no metric, label, rule or limit; the files name the facts, and the pack declares what each fact is.

## Snapshot files

| Format | Holds |
|--------|-------|
| `flow-metrics/1` | `source`, `read_at`, and `queries`: each with the `query` text, the `fact` it fills, the `subject_label` whose value names the subject, and the `response` body of `/api/v1/query` |
| `flow-traces/1` | `source`, `extracted_at`, and `traces`: each with `trace`, optional `title` and `url`, and `facts` spelled as in a case file. The coordinator extractor also writes its source paths, window and role. Audited use checks these against the registered program's check-in log and actions file and the configured obligations note and role. The audit derives the facts from those sources to verify the extract. |

A sample value fills a fact only when it is exactly that type: a whole number for an integer or a time in seconds, 0 or 1 for a boolean. Anything else leaves the fact missing with the reason; nothing is rounded.

## Behavior

Facts of one subject id from several files are merged, and a trace's title and url are kept. Two samples of one response that name the same subject leave that fact missing, with the reason. A fact a file does not give is missing with the reason, as in FR-071. A query whose response is not a successful vector, or that fills a fact no rule of the pack reads, is listed as not used and fills nothing. Exit status is 0 when every rule holds on every subject and every query was used, 1 otherwise, 3 when the pack or the `fsl` binary is invalid, and 4 when a file cannot be read or an `fsl` run failed.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-073-AC-1 | Each sample of a successful vector response becomes a fact of the subject its `subject_label` names, typed as the pack declares the fact. A fractional value for an integer, a value other than 0 or 1 for a boolean, and a non-number are missing with the reason. | Test |
| FR-073-AC-2 | A response that is not a successful vector, a sample without the subject label, and a query for a fact no rule reads are listed as not used and fill nothing. | Test |
| FR-073-AC-3 | A trace extract gives one subject per trace; a fact the pack does not declare, or whose value does not fit the declared type, is missing with the reason. Files with another format are errors. | Test |
| FR-073-AC-4 | The facts of metric and trace files for one subject are evaluated together with the pack, and a broken rule is reported with the subject, the witness and the facts used. | Test |
| FR-073-AC-5 | An external check with auditing enabled accepts trace-only input when structured provenance for every underlying extracted source establishes the verified registered program. Metrics-only and mixed metric-and-trace audited input are refused; missing or mismatched trace provenance is refused. Each refusal and each evaluated subject/rule records a private judgement identifying destination verification separately from input verification, source classes and provenance, rule, effective inputs, answer including cannot decide, evaluator version, reading time and observation-only outcome. A source omission or preflight failure remains visible. Later effects require an independent receipt. | Test |

## Dependencies

- [FR-071](./FR-071-flow-check.md), the pack runner.
