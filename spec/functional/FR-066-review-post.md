---
id: FR-066
title: Record a review or a disposition round on the ticket in one command
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-064"
    type: depends_on
---
# FR-066. Record a review or a disposition round on the ticket in one command

## Description

`ix-board review post` SHALL record one review method's result, or one disposition round of it, as one marked comment on the pull request's tracker ticket. The reviewer supplies the ticket, the pull request, the method, the reviewed head and the SpecReview (SR) file the method wrote. The command SHALL allocate the SR identifier, build the marker and the data block from the SR file, validate both, refuse a duplicate record, post the comment, add the `has-review` label, read the comment back and verify it. The comment SHALL have the layout the dev-team reviewer role defines (FR-017 of dev-team), so that `ix-board retro eval`, team metrics and lead recovery (FR-064) read it unchanged. Review records go to the tracker only: the command SHALL refuse any GitHub target.

## SR file input

The SR file is a quire `SpecReview` document. The command reads:

- the frontmatter `id` and `type` (`SpecReview`);
- the `## Summary` section, copied into the comment as prose after the verdict heading;
- the `## Findings` table (`ID`, `Severity`, `Summary`, `Refs`), whose `(placeholder)` row marks a clean review;
- for a review, the `## Review data` section: one fenced `yaml` block holding the data block (`clean`, `scope`, `findings`, `bindings`) exactly as it is posted;
- for disposition round `N`, the `## Dispositions (round N)` section: one fenced `yaml` block holding `dispositions` and, when the round found a new defect, `new_findings`; and the `## New findings (disposition pass N)` table when `new_findings` is present;
- the optional `## Notes` section, posted as one `Notes:` line.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-066-AC-1 | A review is refused, naming the rule, when the SR file is not a SpecReview, has no single parseable `## Review data` block, sets `clean` contrary to its findings, lists finding ids other than the `## Findings` table's non-placeholder ids, or gives a finding a severity other than the table's. A finding is refused when a required field is empty, its severity is not `high` or `medium`, a `trace` finding lacks `test_id`, `claimed_ac` or `correct_ac`, or an excerpt exceeds 600 characters. A `wrong` binding is refused when no `trace` finding names its test. | Test |
| FR-066-AC-2 | A review's SR identifier is the highest SR number among the ticket's `reviewer` and `reviewer-dispositions` markers plus one, or the `--first-id` number when that is higher, written with at least three digits. Gaps are not filled. A ticket with no markers starts at `--first-id` or `SR-001`. After posting, the SR file's frontmatter `id` holds the allocated identifier. | Test |
| FR-066-AC-3 | The posted comment's first line is the marker with exactly the fields `repo`, `visibility`, `quoin`, `module`, `id`, `method`, `lang`, `pr`, `head`, `model` and `run` for a review, and `repo`, `visibility`, `quoin`, `module`, `id`, `round`, `head`, `mergeable`, `model` and `run` for a disposition round. The next nonblank line is `**SR-NNN · #N · PASS**` or `FAIL`. A findings or outcomes table follows, then the data block in one fenced `yaml` block inside a `+++ [reviewer data]` section. A clean review posts `clean: true`, `findings: []` and no table rows. Read back through the repository's marker and data-block readers, the comment yields the posted fields and data. A field value with whitespace, a head that is not a full commit hash, and prose with a bare `---` line, a `+++` line or a `yaml` fence are refused. | Test |
| FR-066-AC-4 | A review is refused as a duplicate when the ticket already holds a `reviewer` record for the same pull request, method and head, and refused when it holds one for the same pull request and method at another head; both refusals name the existing SR identifier. A disposition round is refused as a duplicate when the ticket holds a record for the same SR identifier and round, and refused when the round is not above that artifact's latest round. Nothing is posted after a refusal. | Test |
| FR-066-AC-5 | A disposition round takes its SR identifier from the ticket's `reviewer` record for the pull request and method, and is refused when there is none or when the SR file's `id` differs. Its `dispositions` name exactly the findings of that artifact whose latest outcome before this round is `still-open` or missing. A `fixed` row needs `after_excerpt`; any other outcome needs `reason`. `new_findings` ids are new to the artifact and equal the `## New findings (disposition pass N)` table ids. `--mergeable yes` is refused while this round leaves a finding of the artifact `still-open` or adds a new finding. | Test |
| FR-066-AC-6 | A ticket given as a GitHub URL, as `owner/repo#n` or with a `#` is refused as a GitHub target before any tracker call, and so is a ticket key that is not a tracker key `TEAM-n`. The resolved tracker issue must carry the given identifier. | Test |
| FR-066-AC-7 | After a successful post the command adds `has-review`, reusing a workspace or team label of that name and creating it on the ticket's team only when none exists, reads the comment back by id and requires the body as sent and a complete record. It prints one JSON object with the ticket, kind, SR identifier, round, comment id, head, label change and read-back result, and exits 0. A failed read-back exits non-zero and names the comment id. Credentials are never printed. | Test |
| FR-066-AC-8 | `ix-board review post --help` names every input, the SR file sections read, the refusals and the JSON output. | Test |

## Dependencies

- dev-team FR-017, the record format this command writes.
- [FR-064](FR-064-linear-duty-recovery.md), lead recovery, a reader of these records.
