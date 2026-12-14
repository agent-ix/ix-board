---
id: FR-067
title: Tell a code lead whether a pull request's review record allows a merge
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-066"
    type: depends_on
---
# FR-067. Tell a code lead whether a pull request's review record allows a merge

## Description

`ix-board review merge-ready --ticket T --pr <repo>#<n> --head <sha>` SHALL read the ticket's review and lead records and return ready, or not ready with every reason named. It replaces the lead's manual reading of reviewer markers, dispositions and the reviewed head before a merge. It reads only the tracker and, for a final-fix record, the local repository; it decides nothing about checks or GitHub mergeability. Any ambiguity in the records is not ready.

## Records read

- `reviewer` markers whose `pr` names the pull request, less those superseded under FR-066;
- `reviewer-dispositions` markers bound to one of those reviews;
- `lead-record` markers with `kind=rebase` or `kind=final-fix` whose `pr` names the pull request.

A dispositions record is bound to a review when exactly one `reviewer` record on the ticket has the same repository and SR identifier, and the same pull request when the dispositions marker names one. With none or several such records it is unbound. A dispositions record is never matched by SR identifier alone.

## Coverage rule

The reviewed head is the `head` of the latest-created `reviewer` or bound `reviewer-dispositions` record of the pull request. A head is covered when it is the reviewed head, or one step from a covered commit `C`: a `rebase` record with `exit=0` leads from `C` to it, or a `final-fix` record leads from `C` to it and `git diff --numstat` between the two adds at most one line and deletes at most one line. A lead record whose `from` or `head` is not a full commit hash is invalid and never reaches git. A `final-fix` record closes the findings it names only when it is a step of the chain that covers the head being checked.

## Exit status

| Exit | `review post` | `review merge-ready` |
|------|---------------|----------------------|
| 0 | posted, read back, SR id unique | ready |
| 1 | - | not ready |
| 2 | refused, nothing posted | refused (GitHub target) |
| 3 | invalid input, nothing posted | invalid input |
| 4 | tracker failure, or posted and the read-back failed (comment id given) | tracker failure |
| 6 | posted, SR id collision | - |
| 7 | posted, SR file id not written | - |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-067-AC-1 | With no `reviewer` record for the pull request the result is not ready with `no_review_record`. Each `--method` with no `reviewer` record for the pull request is named as `method_not_reviewed`. A record for the pull request whose marker or data block is incomplete is named as `invalid_record` with its comment id. Records of other pull requests on the ticket are ignored unless they share an SR identifier with this pull request (AC-7). | Test |
| FR-067-AC-2 | An artifact whose review has findings and no bound `reviewer-dispositions` record is named as `artifact_without_dispositions`. A clean artifact needs no dispositions record. | Test |
| FR-067-AC-3 | Every finding of an artifact, from its review and from each bound round's `new_findings`, is judged by its row in the highest bound round that has one. A finding whose latest outcome is `still-open` or missing is named as `finding_open` with that outcome, unless a `final-fix` record on the chain that covers the head names it as `SR-NNN/FND-NNN`. A final-fix record off that chain closes nothing. An earlier `still-open` superseded by a later closing outcome is closed. | Test |
| FR-067-AC-4 | A head that is not covered from the reviewed head under the coverage rule is named as `head_not_covered` with both heads. A passing rebase record and a one-line final fix extend coverage; a failed rebase check, a two-line fix, a fix whose diff cannot be computed and a broken chain do not. A lead record with an option-shaped or short commit value is `invalid_record` and git is never run with it. | Test |
| FR-067-AC-5 | The command prints one JSON object with `ready`, the ticket, pull request, head, reviewed head, the artifacts read and `reasons`. Exit statuses follow the exit-status table: 0 ready, 1 not ready, 2 a GitHub target refused before any tracker call, 3 an invalid input, including a ticket the tracker resolves to another identifier, 4 an unreadable tracker. | Test |
| FR-067-AC-6 | `ix-board review merge-ready --help` names every input, the binding and coverage rules, every reason and the exit-status table. | Test |
| FR-067-AC-7 | When another `reviewer` record on the ticket, of this or another pull request, carries the repository and SR identifier of one of this pull request's reviews, the result is not ready with `sr_id_collision` naming every such record. A dispositions record with one of this pull request's SR identifiers, or naming this pull request, that cannot be bound to exactly one review is named as `unbound_dispositions` and closes no finding. The dispositions of another pull request never close this pull request's findings. | Test |

## Dependencies

- [FR-066](FR-066-review-post.md), the producer of the review records and the collision procedure.
- dev-team FR-017, the definitions of findings, latest outcome and coverage.
