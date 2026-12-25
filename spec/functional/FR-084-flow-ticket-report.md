---
id: FR-084
title: Report each ticket's stage time, builds, review rounds and tokens
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-082"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-065"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-078"
    type: depends_on
provenance:
  source: SWM-1078
---
# FR-084: Report each ticket's stage time, builds, review rounds and tokens

## Description

`ix-board flow ticket-report --ticket <key>` (repeatable) SHALL print, per ticket, the time in each stage, the builds, the review rounds and findings, and the tokens by role and model, each read from the record that holds it. A figure with no record is printed as `not recorded` with the reason; it is never defaulted to zero or estimated. It writes nothing.

## Behavior

- Stage time reads an observation log (FR-078) named by `--log` and `--lifecycle`. The log is by change, so `--change TICKET=repository#number` names the changes of a ticket. Time in a state is the time between a reading that enters it and the reading that leaves it; repeated readings of the same state do not split it. The state a change is in now is listed with its start and its time so far is not counted.
- When the tracker is read (`--reviews`), a ticket with no `--change` takes the GitHub pull requests attached to it in the tracker as its changes, written `owner/name#number`; a `--change` for the ticket wins. A ticket with no attached pull request has no change.
- Builds read the ix-build `builds.jsonl` files named by `--builds`, one per host: finished requests, queue wait, run time, failures by code, wait causes and hosts. A request written twice, in one file or two, counts once; a line that does not parse is left out. A file that cannot be read is named in the unavailable sources and the others are still used; a figure is missing only when no file could be read.
- A build whose ticket is a batch or a landing group of the plan (`flow batch-report`, `flow round`) is shown against each asked member ticket of the group and counts once in the report's matched total. A request of no asked ticket or group is unmatched. The report gives the matched and unmatched request counts, the latest record time of each host and the latest record time and modification time of each file.
- Reviews read the review records on the ticket (FR-082) when `--reviews` is given. A ticket report and a batch report show, beside the review records, the number of distinct (pull request, head) pairs the review records and their dispositions name, counted once for a pull request shared by tickets; for a ticket with several pull requests it is the sum over them, not a per-change figure. For one change it is the `review_rounds` figure the change pack's `ReviewRoundsWithinLimit` rule reads.
- Tokens read the collector state files named by `--tokens`, one per host (FR-065): the live series each holds and the durable records of the series that expired. A series life (labels and `born`) found in several files, or live and later expired, counts once, and with `--live-since` the live series is read from this host's session files. The two are listed side by side and are not added, because they cover different spans and may overlap.
- With `--change-pack` the stages are also split into working and waiting time and listed as segments, as [FR-086](./FR-086-flow-measures.md) says.
- Build records are reported with the requests matched to an asked ticket or landing group and those not, the latest record time of each host and each file, and each file's modification time; token files with the latest record growth of each. A build submitted with a batch or a landing group as its ticket is shown against each asked member and counts once, also in a batch's total.
- A builds or token source left out of the command is read, by `flow batch-report`, from the `[flow]` key of the configuration file (`{program}` filled with the program), and by `flow ticket-report`, which names no program, from no configuration; both else read where ix-build and ix-team-exporter write it (FR-087-AC-8). A default location that holds no file is left out and is not unavailable; a path named by a flag or by the `[flow]` key that holds no file is unavailable.
- A source that was named and could not be read is listed under `unavailable`, the figures that needed it say `not recorded`, and the exit status is 1.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-084-AC-1 | Time per stage is the time between state changes, summed over the ticket's changes; repeated readings of a state do not split it. | Test |
| FR-084-AC-2 | A change the log never read gives `not recorded` for stages. | Test |
| FR-084-AC-3 | Builds are counted per ticket from `builds.jsonl`, once per request, and an unparseable line is skipped and counted nowhere. | Test |
| FR-084-AC-4 | Tokens of a ticket are summed by role and model from the durable records and from the live series, listed apart. | Test |
| FR-084-AC-5 | A token source that was not named and has no default file, not read, or holds nothing for the ticket gives `not recorded` with the reason. | Test |
| FR-084-AC-6 | The exit status is 0 when every named or defaulted source that exists was read and 1 when one was not. | Inspection |
| FR-084-AC-7 | With the tracker read, a ticket no `--change` names takes the pull requests attached to it as its changes, a `--change` is kept over them, a ticket with none attached has no change, and a ticket the tracker cannot read is listed as unread. | Test |
| FR-084-AC-8 | A build whose ticket is a batch or a landing group is shown against each asked member ticket of the group, and counts once in the matched total and once in the builds of a batch that holds several members. | Test |
| FR-084-AC-9 | The report gives the number of build requests matched to an asked ticket or group and the number not matched, each request once. | Test |
| FR-084-AC-10 | The report gives the latest record time of each builds host and file, each builds file's modification time, and the latest record growth of each token state file. | Test |
| FR-084-AC-11 | A builds or token file that cannot be read is named in `unavailable` and the others are still used; the figure is missing only when no file could be read. | Test |
| FR-084-AC-12 | A token record found in several files with the same series and `born` counts once, as the one that grew last. | Test |
| FR-084-AC-13 | The reports give, beside the review records, the number of distinct (pull request, head) pairs the review records and their dispositions name: one count per change, the `review_rounds` of a change pack; the same pull request head on two tickets counts once, and two reviews at one head and one at another give 2. | Test |
| FR-084-AC-14 | A token series read live from a collector state file and later found in the durable records with the same series and `born` counts once, and a state file with live series and no records file is read without error. | Test |

## Dependencies

- [FR-082](./FR-082-review-stats.md), the review figures.
- [FR-065](./FR-065-retro-cost-per-pr.md), the durable token records and the live series.
- [FR-078](./FR-078-flow-history.md), the observation log.
