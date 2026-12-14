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

`ix-board review merge-ready --ticket T --pr <repo>#<n> --head <sha>` SHALL read the ticket's review and lead records and return ready, or not ready with every reason named. It replaces the lead's manual reading of reviewer markers, dispositions and the reviewed head before a merge. It reads only the tracker and, for a final-fix record, the local repository; it decides nothing about checks or GitHub mergeability.

## Records read

- `reviewer` markers whose `pr` names the pull request;
- `reviewer-dispositions` markers whose `repo` and `id` match one of those;
- `lead-record` markers with `kind=rebase` or `kind=final-fix` whose `pr` names the pull request.

## Coverage rule

The reviewed head is the `head` of the latest-created `reviewer` or `reviewer-dispositions` record of the pull request. A head is covered when it is the reviewed head, or one step from a covered commit `C`: a `rebase` record with `exit=0` leads from `C` to it, or a `final-fix` record leads from `C` to it and `git diff --numstat` between the two adds at most one line and deletes at most one line.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-067-AC-1 | With no `reviewer` record for the pull request the result is not ready with `no_review_record`. Each `--method` with no `reviewer` record for the pull request is named as `method_not_reviewed`. A record for the pull request whose marker or data block is incomplete, or a second `reviewer` record for the same artifact, is named as `invalid_record` with its comment id. Records of other pull requests on the ticket are ignored. | Test |
| FR-067-AC-2 | An artifact whose review has findings and no `reviewer-dispositions` record is named as `artifact_without_dispositions`. A clean artifact needs no dispositions record. | Test |
| FR-067-AC-3 | Every finding of an artifact, from its review and from each round's `new_findings`, is judged by its row in the highest round that has one. A finding whose latest outcome is `still-open` or missing is named as `finding_open` with that outcome, unless a `final-fix` record names it as `SR-NNN/FND-NNN`. An earlier `still-open` superseded by a later closing outcome is closed. | Test |
| FR-067-AC-4 | A head that is not covered from the reviewed head under the coverage rule is named as `head_not_covered` with both heads. A passing rebase record and a one-line final fix extend coverage; a failed rebase check, a two-line fix, a fix whose diff cannot be computed and a broken chain do not. | Test |
| FR-067-AC-5 | The command prints one JSON object with `ready`, the ticket, pull request, head, reviewed head, the artifacts read and `reasons`, and exits 0 when ready and 1 when not. A GitHub target is refused with exit 2 before any tracker call; an unreadable tracker exits 4. | Test |
| FR-067-AC-6 | `ix-board review merge-ready --help` names every input, the coverage rule, every reason and the exit statuses. | Test |

## Dependencies

- [FR-066](FR-066-review-post.md), the producer of the review records.
- dev-team FR-017, the definitions of findings, latest outcome and coverage.
