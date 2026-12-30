---
id: FR-103
title: Correct a forecast by the error of earlier ones and show their record
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-091"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-100"
    type: depends_on
provenance:
  source: SWM-1492
---
# FR-103: Correct a forecast by the error of earlier ones and show their record

## Description

A forecast SHALL compare the issued forecasts of its program with what happened, move and widen its own
ranges by the error found, and show beside each range how often earlier ones like it held.

## Inputs

- The issued forecasts of the program from the archive that this forecast would be stored in
- The final states of tickets and batches in the log at the cut

## Outputs

- In `forecast-issued/1` and `/2`: the corrected ranges in `items`, `starts`, `goals`, `targets` and
  `operations`, the item ranges before the correction in `uncorrected`, and the `track` of each lead time
- In `forecast-score/1`: the range before the correction, and in the scoreboard its median error

## Behavior

### What counts as the same kind

Forecasts are of the same kind when they are of one program, one format and one model version. A lead
time is the time from the schedule origin of a forecast to its median. It falls in one of the bands of
FR-091: under one day, one to seven days, and over seven days.

### What is compared

An item counts once in each band, with the first of its forecasts there, and only after the end of its
range. Before that, the early finishes would be compared without the late ones. An item that is still
open by then counts as finished at the cut and outside its range. Its error is that of the range before
the correction. A cancelled item, a voided forecast of an item and an item without a known finish time do
not count.

A band needs 10 of these items. With fewer the forecast changes nothing in the band, and the track
says how many there are and how many it needs.

### The correction

The shift of a band is the median, over its items, of the real lead time divided by the forecast one.
It is at least a quarter and at most four. The forecast SHALL multiply each lead time by the shift of
its band. A later date never comes before an earlier one through this: where the shift of a longer band
would do that, the date is that of the end of the shorter band.

After the shift, a band is widened around the median by the smallest factor with which 80 percent of its
items fall in their range. The factor is at least 1 and at most 10. For this a side of a range counts as
at least a twentieth of the lead time.

The forecast SHALL correct each replay of a ticket, batch and operation. Within a replay no item then
ends before one that it waits for. The finish of a goal and the chance of a target follow from the
corrected replays. No date comes before the schedule origin. An operation with a confirmed booking keeps
its times.

A comparison of [FR-101](./FR-101-compare-plans.md) corrects each plan like the forecast itself.

### The track record

For each band the forecast gives how many items were compared, how many of them finished inside the
range they were given, how many are needed, and the shift and the widening that it used. The scoreboard
of FR-091 gives, for a band with corrected forecasts, the median error without the correction too.

A forecast that was issued without these fields is read as before.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-103-AC-1 | After 10 items that took twice their forecast lead time, a forecast in that band has twice the lead time, and keeps the range before the correction. | Test |
| FR-103-AC-2 | With 9 items every range is unchanged, and the track gives 9 of 10. | Test |
| FR-103-AC-3 | With a right median and ranges that hold for half of the items, a range is widened until it would hold 8 of 10. | Test |
| FR-103-AC-4 | An item with three forecasts in one band counts once, and not before the end of its range. A cancelled or voided one does not count. One that is open after its range counts as outside. | Test |
| FR-103-AC-5 | Of any two dates the later one is not before the other after the correction, also across bands with other shifts. An item does not end before one that it waits for in the same replay. | Test |
| FR-103-AC-6 | The chance of a target follows from the corrected replays, and a comparison of a plan with itself gives the corrected finish. | Test |
| FR-103-AC-7 | The scoreboard gives the median error with and without the correction. A forecast after a correction learns from the uncorrected ranges. | Test |

## Dependencies

- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the archive, the scores and the lead time bands.
- [FR-100](./FR-100-forecast-what-is-delivered.md), the goals and the chance of a target.
