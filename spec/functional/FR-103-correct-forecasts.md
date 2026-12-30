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
  `operations`, the item ranges before the correction in `uncorrected`, the pace in `pace_ms`, and the
  `track` of each lead time
- In `forecast-score/1`: the range before the correction, and in the scoreboard its median error

## Behavior

### What counts as the same kind

Forecasts are of the same kind when they are of one program, one format and one model version. A lead
time is the time from the schedule origin of a forecast to its median. It falls in one of the bands of
FR-091: under one day, one to seven days, and over seven days.

### What is compared

An item counts once in each band, with the first of its forecasts there. It counts only when twice the
time to the end of its range has passed, whether it has finished or not. Before that, the early finishes
would be compared without the late ones. An item that is still open by then counts as finished at the
cut and outside its range. A cancelled item, a voided forecast of an item, an item without a known
finish time and one that had finished before the forecast do not count. Neither does a forecast with a
lead time under 15 minutes.

The error of an item is that of its range before the correction. Finished work also changes the samples
of FR-091, so the same error could count twice. The forecast SHALL therefore record its pace, the median
time of the finished journeys, and take the lead times of an earlier forecast times the pace of today
divided by the pace of then. An earlier forecast without a pace is taken as it is.

A band needs 10 of these items. With fewer it gives no correction, and the track says how many there
are and how many it needs.

### The correction

The shift of a band is the median, over its items, of the real lead time divided by the forecast one.
It is at least a quarter and at most four. From the median lead time of its items on, and in the
shortest band from the start, a lead time is multiplied by the shift of its band. Between the end of
the shorter band and that median the dates run evenly from the one to the other. A band without enough
items keeps the distances between its dates and moves with the end of the band before it. The shift
never puts a later date on or before an earlier one. So where a band has a much smaller shift than the
one before it, the dates up to that median still move apart by a quarter of the time between them, and
the shift of the band holds only in part.

After the shift, a range is widened around its median by the factor of its band. That is the smallest
with which 80 percent of the compared items fall in their range, at least 1 and at most 10. For this a
side of a range counts as at least a twentieth of the lead time, and a range that is narrower is given
that side before it is widened. A start is widened around its own median.

The forecast SHALL correct each replay of a ticket, batch and operation. Within a replay no item then
starts before an item that it depends on has ended, and none ends before the one that lands before it.
The correction moves dates and does not schedule again, so two items that share a worker can overlap.
An item without work of its own ends with
the last that it waits for. The finish of a goal and the chance of a target follow from the corrected
replays. No date comes before the schedule origin. An operation with a confirmed booking keeps its times.

A comparison of [FR-101](./FR-101-compare-plans.md) corrects each plan like the forecast itself.

A preview or a comparison that cannot read the archive says so and is not corrected. A forecast is not
issued without the archive.

### The track record

For each band the forecast gives how many items were compared, how many of them finished inside the
range they were given, how many are needed, their median lead time, and the shift and the widening that
it used. The scoreboard of FR-091 gives, for a band with corrected forecasts, the median error without the correction too. The forecast that the `delivery` section carries
([FR-100](./FR-100-forecast-what-is-delivered.md)) has the track record too.

A forecast that was issued without these fields is read as before.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-103-AC-1 | After 10 items that took twice their forecast lead time, a forecast in that band has twice the lead time, and keeps the range before the correction. | Test |
| FR-103-AC-2 | With 9 items every range is unchanged, and the track gives 9 of 10. | Test |
| FR-103-AC-3 | With a right median and ranges that hold for half of the items, a range is widened until it would hold 8 of 10, also when it had no width. | Test |
| FR-103-AC-4 | An item with three forecasts in one band counts once, and not before twice the time to the end of its range. A cancelled or voided one, and one that had finished before, do not count, nor does a lead time under 15 minutes. One that is still open counts as outside. | Test |
| FR-103-AC-5 | The shift keeps the order of any two dates, also across bands with other shifts, and a band without a record keeps its distances. In a replay no item starts or ends before the end of one that it depends on. | Test |
| FR-103-AC-6 | The chance of a target follows from the corrected replays, a comparison of a plan with itself gives the corrected finish, and an item that has only a booked operation keeps its times. | Test |
| FR-103-AC-7 | The scoreboard gives the median error with and without the correction. A forecast after a correction learns from the uncorrected ranges. | Test |
| FR-103-AC-8 | When the samples have since become twice as slow, ten items that took twice their forecast lead time give no shift. | Test |
| FR-103-AC-9 | With an archive that cannot be read, a preview goes on without a correction and issuing is refused. | Test |

## Dependencies

- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the archive, the scores and the lead time bands.
- [FR-100](./FR-100-forecast-what-is-delivered.md), the goals and the chance of a target.
