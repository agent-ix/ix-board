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

Operating authorization is governed by [FR-1685](../machines/review/FR-1685.md) and [FR-1686](../machines/finding/FR-1686.md). Publication requires the original protected M31 operation and current M45/M46 owner checks. An uninstalled owner adapter returns unavailable before any provider mutation. The record construction, conflict detection and provider request accounting below remain subordinate mechanisms; they authorize no direct posting or unbound terminal disposition.

`ix-board review post` SHALL record one review method's result, or one disposition round of it, as one marked comment on the pull request's tracker ticket. The reviewer supplies the ticket, the pull request, the method, the reviewed head and the SpecReview (SR) file the method wrote. The command SHALL allocate the SR identifier, build the marker and the data block from the SR file, validate both, refuse a duplicate record, post the comment, read it back, verify it, check that no other reviewer record took the same SR identifier and add the `has-review` label. One call can record several methods, or the same round of several methods. The comment SHALL have the layout the dev-team reviewer role defines (FR-017 of dev-team), so that `ix-board retro eval`, team metrics and lead recovery (FR-064) read it unchanged. Review records go to the tracker only: the command SHALL refuse any GitHub target.

## SR file input

The SR file is a quire `SpecReview` document. The command reads:

- the frontmatter `id` and `type` (`SpecReview`);
- the `## Summary` section, copied into the comment as prose after the verdict heading;
- the `## Findings` table (`ID`, `Severity`, `Summary`, `Refs`), whose `(placeholder)` row marks a clean review;
- for a review, the `## Review data` section: one fenced `yaml` block holding the data block (`clean`, `scope`, `findings`, `bindings`) exactly as it is posted;
- for disposition round `N`, the `## Dispositions (round N)` section: one fenced `yaml` block holding `dispositions` and, when the round found a defect, `new_findings`; and the `## New findings (disposition pass N)` table when `new_findings` is present;
- the optional `## Notes` section, posted as one `Notes:` line.

## SR identifier ownership

For one repository on one ticket, an SR identifier belongs to the earliest `reviewer` record that carries it, by creation time and then comment id. Any later `reviewer` record with the same repository and SR identifier is a collision loser. Every reader of reviewer records in this repository (`review post`, `review merge-ready`, team metrics, lead recovery and retro evaluation) ignores a loser, deterministically and for good. Nothing is deleted and no record refers to another. The rule reads only the marker line, so readers that validate records differently agree on the owner. Allocation and the duplicate check read live records only, so a loser never blocks the re-post.

Two reviewers posting at once can allocate the same SR identifier. After posting, the command reads the review records of the ticket that were created or edited since shortly before the newest one of its first read, by the tracker's own times. The new identifier is above every identifier of the first read, so a record that carries it too is one of these. If its own record is a loser, it reports `sr_id_collision` with the winner's comment id and its own, and the reviewer runs the same `review post` again. The re-post allocates the next free identifier. If the winner already records the same pull request, method and head, the re-post is refused as a duplicate, because that review already exists.

## Tracker requests

The number of other comments on the ticket does not change what a post costs. A call makes one request for the ticket and its review records, one more for each further 100 of them, one for each record it posts, and one that lists the review records changed since the first read, in which every posted comment is read back. A ticket without the `has-review` label adds at most three. The last read lists several pages only when more than 100 review records changed since the first read.

| Call | Requests, label present | Requests, label created |
|------|-------------------------|-------------------------|
| one record | 3 | 6 |
| six records | 8 | 11 |

A posted comment that the last read does not list yet is read by its id, one more request for that comment.

The protected writer makes three requests and the protected reader two. Both read the review and lead records of the issue, which are all that the record parser reads, and one more page for each further 100 of them.

## Exit status

| Exit | `review post` | `review merge-ready` |
|------|---------------|----------------------|
| 0 | posted, read back, SR id unique | ready |
| 1 | - | not ready |
| 2 | refused, this record not posted | refused (GitHub target) |
| 3 | invalid input, nothing posted | invalid input |
| 4 | tracker failure, or posted and the read-back failed (comment id given), or not known to be posted (`write_unknown`) | tracker failure |
| 6 | posted, SR id collision | - |
| 7 | posted, SR file id not written | - |

With several records the status speaks for one of them, and others may have been posted: each object of `records` says what became of its record.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-066-AC-1 | A review is refused, naming the rule, when the SR file is not a SpecReview, has no single parseable `## Review data` block, sets `clean` contrary to its findings, lists finding ids other than the `## Findings` table's non-placeholder ids, or gives a finding a severity other than the table's. A finding is refused when a required field is empty, its severity is not `high` or `medium`, a `trace` finding lacks `test_id`, `claimed_ac` or `correct_ac`, or an excerpt exceeds 600 characters. A `wrong` binding is refused when no `trace` finding names its test. | Test |
| FR-066-AC-2 | A review's SR identifier is the highest SR number among the ticket's live `reviewer` and `reviewer-dispositions` markers plus one, or the `--first-id` number when that is higher, written with at least three digits. Gaps are not filled. A ticket with no markers starts at `--first-id` or `SR-001`. After a post whose record is not a collision loser, the SR file's frontmatter `id` holds the allocated identifier. | Test |
| FR-066-AC-3 | The posted comment's first line is the marker with exactly the fields `repo`, `visibility`, `quoin`, `module`, `id`, `method`, `lang`, `pr`, `head`, `model` and `run` for a review, and `repo`, `visibility`, `quoin`, `module`, `id`, `pr`, `round`, `head`, `mergeable`, `model` and `run` for a disposition round. The next nonblank line is `**SR-NNN · #N · PASS**` or `FAIL`. A findings or outcomes table follows, then the data block in one fenced `yaml` block inside a `+++ [reviewer data]` section. A clean review posts `clean: true`, `findings: []` and no table rows. Read back through the repository's marker and data-block readers, the comment yields the posted fields and data. A field value with whitespace, a head that is not a full commit hash, and prose with a bare `---` line, a `+++` line or a `yaml` fence are refused. | Test |
| FR-066-AC-4 | A review is refused as a duplicate when the ticket already holds a `reviewer` record for the same pull request, method and head, and refused when it holds one for the same pull request and method at another head; both refusals name the existing SR identifier. A disposition round is refused as a duplicate when the ticket holds a record bound to the same review and round, and refused when the round is not above that review's latest round. Nothing is posted after a refusal. | Test |
| FR-066-AC-5 | A disposition round takes its SR identifier from the ticket's live `reviewer` record for the pull request and method, and is refused when there is none or when the SR file's `id` differs. Its `dispositions` name exactly the findings of that review whose latest outcome, from the dispositions records bound to it, is `still-open` or missing. A `fixed` row needs `after_excerpt`; any other outcome needs `reason`. `new_findings` ids are new to the artifact and equal the `## New findings (disposition pass N)` table ids. `--mergeable yes` is refused while this round leaves a finding of the artifact `still-open` or adds a new finding. | Test |
| FR-066-AC-6 | A ticket given as a GitHub URL, as `owner/repo#n` or with a `#` is refused as a GitHub target before any tracker call, and so is a ticket key that is not a tracker key `TEAM-n`. A ticket the tracker resolves to another identifier is refused before anything is posted. | Test |
| FR-066-AC-7 | After a successful post the command adds `has-review`: it reuses a workspace label or a label of the ticket's team with that name, and creates the label on the ticket's team only when neither exists. It reads the comment back in the last read of the call, or by its id when that read does not list it, and requires the body as sent and a complete record. It prints one JSON object with the outcome, ticket, kind, SR identifier, round, comment id, head, label change and read-back result. A failed read-back exits 4 and names the comment id. Exit statuses follow the exit-status table. Tracker requests and errors carry no credential. | Test |
| FR-066-AC-8 | `ix-board review post --help` names every input, the SR file sections read, the refusals, the SR identifier ownership rule and what to do after a collision, the JSON output and the exit-status table. | Test |
| FR-066-AC-9 | A posted review whose repository and SR identifier an earlier `reviewer` record on the ticket already carries has the outcome `sr_id_collision` with exit 6, naming the winner's comment id and its own, and keeps the SR file's old id. Every reader ignores a collision loser: `review post`, `review merge-ready`, team metrics, lead recovery and retro evaluation read the winner only, retro evaluation also when the winner was posted before the evaluated window. Running `review post` again allocates the next free identifier, or is refused as a duplicate when the winner records the same pull request, method and head. A record that is the earliest carrier of its SR identifier reports no collision. | Test |
| FR-066-AC-10 | A comment posted and read back whose allocated id cannot be written into the SR file has the outcome `sr_file_not_updated` with exit 7, the comment id and SR identifier, and the write error. | Test |
| FR-066-AC-11 | When `--module` is omitted, the module is `spec-artifacts-process@<ref>` read from that module's own entry of `quoin module list` (its `ref`, else the `version` of an npm module); another module whose entry has no `ref` does not fail the listing, and a listing without the module or without its ref or version is refused naming which. | Test |
| FR-066-AC-12 | For a managed review reserved by the protected controller, the host review adapter accepts a versioned request on a private Unix socket from the configured runtime UID, PID, process start time and executable identity. The private configuration binds mode, immutable Linear workspace, issue and author, ticket, canonical GitHub pull request, candidate and method. The writer checks the exact open GitHub candidate and Linear posting identity and issue before it submits the approved original marker body once, returning the provider-assigned comment ID. A separate reader process uses provider reads to establish the current candidate and the exact original comment in the complete history of the issue's review and lead records and checks the owning review parser's decision before returning the observation. Refuse wrong peers or mode, expired or out-of-scope operations, stale candidates and missing, changed or conflicting original review evidence. The runtime retains responsibility for native-turn authority, durable spend and recovery. Credential values stay on the host and are absent from both protocol directions. | Test |
| FR-066-AC-13 | Each ordinary `review post` invocation records its program and full lane address in every admitted tracker request when those are supplied with `--program` and `--lane` or, for one not given there, by the environment as FR-031-AC-10 says, or otherwise resolved through the existing verified caller and unique default-program selection. A native Codex child may be attributed to its root lead only through a bounded, unique session-metadata parent chain and that exact root session's single fresh verified Herdr registration on this machine. Conflicting, missing, cyclic, overlong, stale or wrong-machine evidence supplies no inferred identity. Missing or ambiguous identity remains absent; attribution grants no posting authority. The command family remains `review.post` unless an existing safe caller override names its launcher. | Test |
| FR-066-AC-14 | Ordinary review posts read fresh ticket identity, labels and all comments that can carry a reviewer or reviewer-dispositions marker, without paging unrelated operational comments. A conservative provider filter may include false positives but must retain every accepted marker, including leading whitespace and malformed records that still reserve an SR identifier. Allocation, duplicate refusal, dispositions and the post-write collision check give the results a read of every comment would, across repeated invocations and filtered comment pages. The provider filter of the protected operations retains `lead-record` markers as well, and the record parser reads the same records from the retained comments as from all of them. No cached workspace snapshot substitutes for these live reads. | Test |
| FR-066-AC-15 | One call reads the ticket's review history once. With the label present and at most 100 review records, one record costs three tracker requests and six records cost eight; a label that has to be found, created and added costs three more. The counts are the same with 0, 100 and 500 unrelated comments on the ticket. The last read, which reads the posted comments back and checks for a concurrent record with the same SR identifier, lists only review records changed since shortly before the newest of the first read, finds one that was created or edited in that time, and does not depend on this host's clock. A protected post costs three requests and its read-back two, with any number of unrelated comments. | Test |
| FR-066-AC-16 | `review post` accepts several records for one ticket, pull request, head and round: `--method` and `--file` are repeated in pairs, and `--lang` is given once or once for each. Counts that do not match, a method or file given twice, and a record that is refused for any reason but a duplicate stop the call before anything is posted. Each review takes the next free SR identifier in the order given, and each record is one comment. A record the ticket already holds is refused as a duplicate and the others are posted, so repeating a call posts exactly what is missing. The output is `{"records": [...]}` with the single form's object, the `method` and the `file` of each record in the order given. The exit status is 4 when a record has 4, else the highest status of the records. A call with one record keeps the single form's output. | Test |
| FR-066-AC-17 | A comment create is sent once. One that a request limit held back, on this host or at the tracker, is a `tracker` failure that says it was not posted. When it fails otherwise, the last read of the call looks for the comment by its exact body: a comment that is there is verified and reported as posted. One the tracker refused and does not list is a `tracker` failure. In every other case the record is reported as `write_unknown` with exit 4 and its SR identifier, and the message says that the same command is safe to run again. Records after a failed one are not sent and say so. | Test |
| FR-066-AC-18 | A verified record is added to the review evidence that FR-071 keeps between runs, under the same tracker account. It completes no ticket and settles no pull request there, never replaces a record that evidence already holds, and is not added when no run has begun the evidence. A failure to add it is reported on standard error and changes neither the outcome nor the exit status. | Test |

The runtime and adapter share a 512 KiB request frame bound including the newline and an 8 MiB response frame bound. The reader request can carry a 32 KiB original body twice as escaped JSON. An authenticated writer accepts one operation attempt. The read-only reader can serve another read after returning a response.

## Dependencies

- dev-team FR-017, the record format this command writes.
- [FR-064](FR-064-linear-duty-recovery.md), lead recovery, a reader of these records.
- [FR-071](FR-071-flow-check.md), whose kept review evidence takes the posted records.
