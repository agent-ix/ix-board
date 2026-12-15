---
id: FR-069
title: Blocks of work with one identity across tracker, lane scope and pull requests
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-035"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-055"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
---
# FR-069: Blocks of work with one identity across tracker, lane scope and pull requests

## Description

A Block is a group of tickets with one cause, delivered as one pull request per repository by
one lane. A program whose assignment mode is `blocks` ([FR-019](./FR-019-program-scope-check.md))
assigns Blocks rather than single ready tickets. A Block is named by a slug: lower-case ASCII
letters, digits and hyphens, starting with a letter or digit, at most 64 bytes.

One slug has four forms, each read and written by one definition:

| Form | Text |
|------|------|
| tracker label | `block/<slug>` |
| PR title prefix | `[block/<slug>]` |
| branch | `block/<slug>` or `block/<slug>/…` |
| lane scope description token | `block/<slug>:` |

The token is exactly `block/<slug>:` starting at the first byte of the lane scope description,
followed by one ASCII space or the end of the description. Any other text is not a token. A lane
holds a Block when, and only when, its lane scope description carries the Block's token. Labels
are the tracker identity of the Block's tickets; a lane scope is never derived from labels.

Only a writer given `--block` (`fleet assign --block`, `scope set --lane --block`) writes a
token. Every other writer of a lane scope removes a leading token from the description it keeps
or is given.

### Pull request attribution

An open PR in a program repository belongs to work in this order:

1. A PR whose title prefix or branch names a Block belongs to that Block only. When both name a
   Block and the slugs differ, the PR belongs to no Block and is flagged.
2. A PR named by an explicit roster binding request belongs to that request.
3. Otherwise the PR's tickets come from tracker attachments and ticket identifiers in its title
   or branch. It belongs to a Block only when every matched ticket carries the same single Block
   label; a ticket with labels of two Blocks gives its PR to neither.

### Lane pull requests

An open PR is a lane's when one of these holds:

1. It belongs to the Block the lane's token names, by the attribution order above.
2. The lane's roster binding requests it.
3. It has no Block identity, belongs to no other Block, and reaches a ticket of the lane scope
   through a tracker attachment or a ticket identifier in its title or branch.

Fleet status reads a lane's open PRs by this rule, from the open-PR record the tick writes and the
cached tracker snapshot.

### Block audit

`ix-board scope blocks --program P [--json]` lists each Block with its tickets, the lanes holding
its token, its open PRs and its flags. It reads the tracker snapshot, the relay lane scopes and the
open-PR record the tick writes; only when that record is absent or older than twice the tick
interval does it scan the program repositories itself.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-069-AC-1 | Every form of a valid slug parses back to the same slug; a slug that is empty, over 64 bytes, starts with a hyphen or holds an upper-case letter or any other character is refused in every form. | Test |
| FR-069-AC-2 | `block/<slug>:` at byte 0 followed by a space or the end is a token; `Block/x:`, ` block/x:`, `block/x`, `block/x:y`, `block/X: …`, `see block/x: …` and `block/x was merged` are not. A lane holds a Block only through its token. | Test |
| FR-069-AC-3 | `fleet assign` without `--block`, `scope set --lane` without `--block` and automation append remove a leading token from the description they keep or are given; text that is not a token is kept unchanged. | Test |
| FR-069-AC-4 | A PR titled `[block/x] …` naming a ticket of Block y belongs to Block x only; a PR whose title and branch name different Blocks belongs to none and is listed under `slug_mismatches`; a PR with no Block identity whose ticket carries labels of two Blocks belongs to neither Block. | Test |
| FR-069-AC-5 | `scope blocks` reports schema version, program, assignment mode, snapshot time, the PR source (`tick_record` with its age, or `live`) and, per Block, its slug, label, tickets with state and label completeness, holding lanes, open PRs with the route that attributed them, and flags; sources that could not be read are listed under `unavailable`. With a current tick-written open-PR record it makes no GitHub request. | Test |
| FR-069-AC-6 | A ticket carrying labels of two Blocks flags each of them `several_blocks` and is listed under `tickets_in_several_blocks`. | Test |
| FR-069-AC-7 | A Block with more than one open PR in one repository is flagged `several_prs_in_repo`. | Test |
| FR-069-AC-8 | In `blocks` mode, an open program-repository PR with no Block identity that names a program ticket carrying no Block label is listed under `unlabelled_prs`; in other modes it is not reported. | Test |
| FR-069-AC-9 | A Block with an open ticket and no open PR by any route is flagged `label_without_pr`. | Test |
| FR-069-AC-10 | A lane holding Block x whose scope tickets carry another Block's label is listed under `lanes_spanning_blocks` and flags Block x `lane_spans_blocks`. | Test |
| FR-069-AC-11 | `scope blocks` exits 1 when any flag is set, any list of findings is non-empty or any source is unavailable, and 0 otherwise. | Test |
| FR-069-AC-12 | For a lane holding Block x: a PR titled `[block/x] …` is the lane's; a PR titled `[block/y] …` is not, even when it names a ticket of the lane scope; a PR without Block identity that names a lane scope ticket in its branch, or is attached to one in the tracker, is the lane's. For a lane with no token, a PR naming its scope ticket is the lane's unless the PR belongs to a Block, and the PR its roster binding requests is the lane's. | Test |

## Dependencies

- [FR-019](./FR-019-program-scope-check.md) holds the assignment mode.
- [FR-030](./FR-030-incremental-linear-cache.md) supplies ticket labels.
- [FR-035](./FR-035-fleet-assign.md) and [FR-055](./FR-055-one-scope.md) write lane scopes.
- [FR-038](./FR-038-fleet-tick.md) writes the open-PR record.
