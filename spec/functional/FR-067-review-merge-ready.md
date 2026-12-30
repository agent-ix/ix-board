---
id: FR-067
title: Tell a code lead whether a pull request's review record allows a merge
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-066"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
---
# FR-067. Tell a code lead whether a pull request's review record allows a merge

## Description

`ix-board review merge-ready --ticket T --pr <repo>#<n> --head <sha>` SHALL read the ticket's review and lead records and return ready, or not ready with every reason named. It replaces the lead's manual reading of reviewer markers, dispositions and the reviewed head before a merge. It reads only the tracker, with a pack the repository's assurance profiles on GitHub, and for a final-fix record the local repository; it decides nothing about checks or GitHub mergeability. Any ambiguity in the records is not ready.

## Records read

- `reviewer` markers whose `pr` names the pull request, less collision losers under the SR identifier ownership rule of FR-066;
- `reviewer-dispositions` markers bound to one of those reviews;
- `lead-record` markers with `kind=rebase` or `kind=final-fix` whose `pr` names the pull request.

A dispositions record is bound to the live review with its repository, SR identifier and pull request. A dispositions record without `pr` binds only when exactly one `reviewer` record on the ticket carries its repository and SR identifier, counting collision losers; while a loser shares the identifier it stays unbound. A dispositions record bound to no live review closes no finding. A dispositions record is never matched by SR identifier alone.

## Required methods

The methods a review must have run are declared, not chosen by the caller:

| From | Methods |
|------|---------|
| `pack` | `required_reviews.methods` of the rule pack `--pack`, `IX_BOARD_FLOW_PACK` or `[flow] pack` of the configuration file names ([FR-071](./FR-071-flow-check.md)) |
| `assurance_profile` | `review_policy.operations` of the repository's own assurance profiles, read when a pack is named |
| `flag` | Each `--method` |

`--method` may add a method and never removes one. A method named by several of them is listed once, under the first in the order of the table.

The assurance profiles of a repository are the `.md` files under `spec/` whose frontmatter has `type: AssuranceProfile`. They are read from GitHub at the commit being merged, so no local directory can change the answer, and the pull request is then named as `<owner>/<repo>#<n>`. Only a profile with `status: active` and `review_policy.mode: require` adds methods. When several do, all their operations are required: a profile's scope is prose, so it cannot exempt a change. Symbolic links and submodules are not followed.

A profile that was not read is never taken as no requirement. It is an error when GitHub cannot be read, the commit is not in the repository, a file cannot be read whole or as text (a file GraphQL cuts short is read whole through REST; one over 16 MiB or not UTF-8 is an error), a profile cannot be parsed, a file lies more than 8 directories below `spec/`, or `spec/` holds more than 5000 `.md` files. A repository without `spec/` has no profile.

A required method matches a record whose `method` is the same text. `spec-review/integrity` does not stand for `spec-review`, nor the reverse.

A declared method, one from the pack or a profile, needs a review record for the head being merged. The head of its review, or of a disposition round recorded after that review, must cover the merge head under the coverage rule. A round checks the whole pull request (dev-team FR-017), so it stands for every review recorded before it. A review by another method does not. A `--method` that is not declared needs a review record of the pull request at any head.

Without a pack the required methods are the `--method` flags alone.

## Coverage rule

The reviewed head is the `head` of the latest-created `reviewer` or bound `reviewer-dispositions` record of the pull request. A head is covered when it is the reviewed head, or one step from a covered commit `C`: a `rebase` record with `exit=0` leads from `C` to it, or a `final-fix` record leads from `C` to it and `git diff --numstat` between the two adds at most one line and deletes at most one line. A lead record whose `from` or `head` is not a full commit hash is invalid and never reaches git. The diff is measured in `--repo-dir`, by default the working directory. A given `--repo-dir` must be a checkout with a remote of the pull request's repository on GitHub; anything else is an error. A `final-fix` record closes the findings it names only when it is a step of the chain that covers the head being checked.

## Exit status

| Exit | `review post` | `review merge-ready` |
|------|---------------|----------------------|
| 0 | posted, read back, SR id unique | ready |
| 1 | - | not ready |
| 2 | refused, this record not posted | refused (GitHub target) |
| 3 | invalid input, nothing posted | invalid input, rule pack or `--repo-dir` |
| 4 | tracker failure, or posted and the read-back failed (comment id given), or not known to be posted (`write_unknown`) | tracker failure, or the assurance profiles were not read |
| 6 | posted, SR id collision | - |
| 7 | posted, SR file id not written | - |

With several records the status speaks for one of them, and others may have been posted: each object of `records` says what became of its record.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-067-AC-1 | With no `reviewer` record for the pull request the result is not ready with `no_review_record`. Each `--method` with no `reviewer` record for the pull request is named as `method_not_reviewed`. A record for the pull request whose marker or data block is incomplete is named as `invalid_record` with its comment id. Records of other pull requests on the ticket are ignored. | Test |
| FR-067-AC-2 | An artifact whose review has findings and no bound `reviewer-dispositions` record is named as `artifact_without_dispositions`. A clean artifact needs no dispositions record. | Test |
| FR-067-AC-3 | Every finding of an artifact, from its review and from each bound round's `new_findings`, is judged by its row in the highest bound round that has one. A finding whose latest outcome is `still-open` or missing is named as `finding_open` with that outcome, unless a `final-fix` record on the chain that covers the head names it as `SR-NNN/FND-NNN`. A final-fix record off that chain closes nothing. An earlier `still-open` superseded by a later closing outcome is closed. | Test |
| FR-067-AC-4 | A head that is not covered from the reviewed head under the coverage rule is named as `head_not_covered` with both heads. A passing rebase record and a one-line final fix extend coverage; a failed rebase check, a two-line fix, a fix whose diff cannot be computed and a broken chain do not. A lead record with an option-shaped or short commit value is `invalid_record` and git is never run with it. | Test |
| FR-067-AC-5 | The command prints one JSON object with `ready`, the ticket, pull request, head, reviewed head, the artifacts read and `reasons`. Exit statuses follow the exit-status table: 0 ready, 1 not ready, 2 a GitHub target refused before any tracker call, 3 an invalid input, including a ticket the tracker resolves to another identifier, 4 an unreadable tracker or assurance profile. | Test |
| FR-067-AC-6 | `ix-board review merge-ready --help` names every input, where the required methods come from, the live-record, binding and coverage rules, every reason and the exit-status table. | Test |
| FR-067-AC-7 | A collision loser is ignored: a pull request whose only reviewer record for a method is a loser is `no_review_record` or `method_not_reviewed` until the review is posted again, and the winner is judged as the artifact. A dispositions record binds to the live review with its repository, SR identifier and pull request; one without `pr` stays unbound while a collision loser carries its repository and SR identifier, so it never closes the winner's findings. A dispositions record naming this pull request that binds to no live review is named as `unbound_dispositions` and closes no finding. | Test |
| FR-067-AC-8 | While a `reviewer` record of the pull request is a collision loser and no live review of the pull request has its method, the result is not ready with `sr_id_lost` naming the SR identifier, the loser's comment id and the owner's comment id, whether or not `--method` is given. Posting the review again under its own identifier clears it. | Test |
| FR-067-AC-9 | With a pack, every method the pack requires is required whatever `--method` names, and `--method` adds to them. The JSON says `required_from: "pack"` and lists each required method with where it came from. Without a pack it says `required_from: "flags"` and requires only the `--method` flags. A pack that cannot be loaded is an error with exit 3 and no result. | Test |
| FR-067-AC-10 | A declared method without a record for the merge head is named as `method_not_reviewed`, with the head it was reviewed at when it has an older record. A review by another method at the merge head does not stand in for it; a disposition round recorded after its review does, and one recorded before it does not. A method matches only a record with the same text. | Test |
| FR-067-AC-11 | With a pack, the operations of every active assurance profile in `require` mode are required too, read from GitHub at the merge head. A `spec/` file too large for one GraphQL answer is read whole and decides nothing unless it is a profile. A profile in `recommend` mode, one that is not active, one outside `spec/` and one behind a link add nothing. Each case in which a profile may be unread is an error with exit 4 that names it. `assurance_profile_read` is true with a pack and false without one, when GitHub is not read. | Test |
| FR-067-AC-12 | A given `--repo-dir` without a remote of the pull request's repository is an error with exit 3 that names both. | Test |
| FR-067-AC-13 | A command that reads the pack of changes takes the directory from `--pack`, else `IX_BOARD_FLOW_PACK`, else `[flow] pack` of the configuration file, and the flag or environment wins over the file. A `[flow] pack` that is not a directory name is an error with exit 3. | Test |

## Dependencies

- [FR-066](FR-066-review-post.md), the producer of the review records and the SR identifier ownership rule.
- dev-team FR-017, the definitions of findings, latest outcome and coverage.
