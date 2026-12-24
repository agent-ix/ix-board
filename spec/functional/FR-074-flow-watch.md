---
id: FR-074
title: Append a reading to the observation log when a change moves
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1034
---
# FR-074: Append a reading to the observation log when a change moves

## Description

`ix-board flow watch --program <P> --pack <DIR> --log <FILE>` SHALL append a reading (FR-071, format `flow-observation/1`) of a change when its state or its findings differ from those of its last reading in the log.

Facts, state and findings are derived with the code of `flow check`. `flow check` stays the reconciliation run: it reads every change in full.

## Behavior

### One pass

1. Read the last reading of each change from the log. The last is the one with the latest time, and the later line of two with the same time. Only readings of the pack's lifecycle count. A last line without a line end is still being written and is not read. A missing log has no readings.
2. List the open pull requests and those merged within `--merged-within` (default `24h`), as `flow check` lists them.
3. Choose the changes to read in full.
4. Read the facts of those changes and run the pack on them.
5. Append a line for each whose state or findings differ from its last reading, and for each that had none.

A pass chooses a change when any of these holds:

- it has no reading in the log;
- a field of the list differs from the one the last full read of this process had. GitHub not having computed `mergeable` is not a difference;
- a source could not be read when this process last read the change;
- this process has not read it, and its last reading has no state, or gives another `conflicting`, or GitHub updated the pull request at or after the time of that reading;
- a lane's turn ended on the pull request's branch at or after its last full read, or its last reading when this process has not read it.

The last one is read from the relay's activity events, by branch name. It reaches changes GitHub does not show, such as a review record posted to a ticket from a checkout of the branch.

A ticket or review change that comes with none of these, and a limit that runs out while nothing else happens, is found by the next `flow check`.

### Sources that were not read

A repository or source that could not be read is reported and the pass goes on. A chosen change whose facts depend on it gets a line with a null `state` and the reason in `state_reason`. A change of a repository that could not be listed gets no line. Without the relay's activity events the pass uses the list alone.

### After a rebuilt log

A past line (FR-078) does not list the rules that could not be told, and a present reading does. The first full read of a change after such a line can therefore append a reading with the same state.

### Changes the list no longer has

A change whose last reading has a state, is not merged, is not in a state no move of the lifecycle file leaves, and is no longer in the list, gets a reading with a null `state` and the reason in `state_reason`, once, so that its last working state does not stand for ever. A change of a repository that could not be listed in this pass is left as it is. A pull request that comes back is read again.

### Loop

Without `--once` a pass starts, the command waits `--interval` (default `60s`) and starts the next. A pass that fails because of a source or an `fsl` run is reported and the next one is tried. A log that cannot be read or written ends the command. On SIGTERM or SIGINT the command finishes the pass it is in, starts no other and exits 0.

With `--once` it makes one pass and exits.

The JSON output is one object per pass on one line, format `flow-watch/1`.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | stopped by a signal, or with `--once` every source was read |
| 1 | with `--once`, a source was not read |
| 3 | the pack, the program or the `fsl` binary is missing or invalid |
| 4 | the log could not be read or written, or with `--once` an `fsl` run failed or no repository could be read |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-074-AC-1 | A pass in which nothing changed appends nothing and reads no change in full. | Test |
| FR-074-AC-2 | A pull request that is merged between two passes has one new reading after the second, with the state the pack gives a merged change. This holds in one process and with `--once`. | Test |
| FR-074-AC-3 | A change that is read again and has the state and findings of its last reading gets no line. | Test |
| FR-074-AC-4 | A chosen change whose facts could not be read gets a line with a null state and the named reason, and is read again in the next pass. | Test |
| FR-074-AC-5 | A turn that ended on the branch of a pull request after its last read makes the pass read it in full. Without the activity events the pass still works and lists them as not read. | Test |
| FR-074-AC-6 | The last reading of a change is found by its time among the lines of the pack's lifecycle. A malformed line is an error that names its number, except an unfinished last line. | Test |
| FR-074-AC-7 | After SIGTERM the pass in progress finishes, no other starts and the command exits 0. A pass that fails because of a source does not end the loop. | Test |
| FR-074-AC-8 | A change that was open and is no longer listed, and is not merged, gets one reading with a null state and the reason, unless its repository was not read; a merged one gets none, and one that comes back is read again. | Test |

## Dependencies

- [FR-071](./FR-071-flow-check.md), the facts, the state derivation, the findings and the log format.
