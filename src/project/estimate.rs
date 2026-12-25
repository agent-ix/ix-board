// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stage durations from finished stays: a median and the quartiles around it.

use std::collections::BTreeMap;

use super::model::StageEstimate;

/// Fewest finished stays a stage needs for an estimate.
pub const MIN_SAMPLES: usize = 3;

/// One finished stay of a change in a state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stay {
    /// What the stay belongs to: a ticket or a pull request.
    pub item: String,
    /// The state.
    pub stage: String,
    /// Its length in seconds.
    pub seconds: i64,
}

/// The value at `numerator`/100 of `sorted`, interpolated between the two nearest.
fn percentile(sorted: &[i64], numerator: usize) -> i64 {
    debug_assert!(!sorted.is_empty());
    let position = (sorted.len() - 1) * numerator;
    let below = position / 100;
    let above = (below + 1).min(sorted.len() - 1);
    let fraction = i64::try_from(position % 100).unwrap_or(0);
    sorted[below] + (sorted[above] - sorted[below]) * fraction / 100
}

/// The median of `values`, which need not be sorted. `None` when empty.
#[must_use]
pub fn median(values: &[i64]) -> Option<i64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    (!sorted.is_empty()).then(|| percentile(&sorted, 50))
}

/// The estimate of each stage that has a stay, by stage, from `stays` less those of the items
/// in `leave_out`.
#[must_use]
pub fn stages(stays: &[Stay], leave_out: Option<&str>) -> BTreeMap<String, StageEstimate> {
    let mut by_stage = BTreeMap::<&str, Vec<i64>>::new();
    for stay in stays
        .iter()
        .filter(|stay| Some(stay.item.as_str()) != leave_out)
    {
        by_stage.entry(&stay.stage).or_default().push(stay.seconds);
    }
    by_stage
        .into_iter()
        .map(|(stage, mut seconds)| {
            seconds.sort_unstable();
            let enough = seconds.len() >= MIN_SAMPLES;
            let estimate = StageEstimate {
                stage: stage.to_owned(),
                samples: seconds.len(),
                median_seconds: enough.then(|| percentile(&seconds, 50)),
                low_seconds: enough.then(|| percentile(&seconds, 25)),
                high_seconds: enough.then(|| percentile(&seconds, 75)),
                no_estimate: (!enough).then(|| {
                    format!(
                        "{} finished stay(s) in {stage}; an estimate needs {MIN_SAMPLES}",
                        seconds.len()
                    )
                }),
            };
            (stage.to_owned(), estimate)
        })
        .collect()
}

/// The estimate of `stage`, or one that says no stay was ever recorded.
#[must_use]
pub fn of(known: &BTreeMap<String, StageEstimate>, stage: &str) -> StageEstimate {
    known.get(stage).cloned().unwrap_or_else(|| StageEstimate {
        stage: stage.to_owned(),
        samples: 0,
        median_seconds: None,
        low_seconds: None,
        high_seconds: None,
        no_estimate: Some(format!("no finished stay in {stage} was recorded")),
    })
}

/// The time a run of stages takes, in seconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PathTotal {
    /// From the quicker quarter of each stage.
    pub low: i64,
    /// From the median of each stage.
    pub median: i64,
    /// From the slower quarter of each stage.
    pub high: i64,
    /// Leading stages that count as zero.
    pub queued: usize,
}

/// The time `path` takes. Leading stages with no estimate are the wait for a lane, which the
/// schedule models: logs begin at a change's pull request, so nothing before it has stays. A
/// later stage with no estimate is a reason.
///
/// # Errors
///
/// The reason the first counted stage without an estimate has none, or that none has one.
pub fn path_total(
    known: &BTreeMap<String, StageEstimate>,
    path: &[String],
) -> Result<PathTotal, String> {
    let stages = path
        .iter()
        .map(|stage| of(known, stage))
        .collect::<Vec<_>>();
    let queued = stages.iter().take_while(|stage| stage.samples == 0).count();
    if queued > 0 && queued == stages.len() {
        return Err(stages[0].no_estimate.clone().unwrap_or_default());
    }
    let mut total = PathTotal {
        low: 0,
        median: 0,
        high: 0,
        queued,
    };
    for stage in &stages[queued..] {
        let (Some(low), Some(median), Some(high)) =
            (stage.low_seconds, stage.median_seconds, stage.high_seconds)
        else {
            return Err(stage.no_estimate.clone().unwrap_or_default());
        };
        total.low += low;
        total.median += median;
        total.high += high;
    }
    Ok(total)
}

/// What changes that ended spent, besides the shortest run of moves: the time in stages off it,
/// such as a fix after review or a block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rework {
    /// Changes it is read from.
    pub samples: usize,
    /// The quicker quarter of the time they spent off the run.
    pub low: i64,
    /// The median.
    pub median: i64,
    /// The slower quarter.
    pub high: i64,
}

/// The rework of the journeys that reached `end`, less `leave_out`. `None` below
/// [`MIN_SAMPLES`] journeys.
#[must_use]
pub fn rework(
    lifecycle: &crate::plan::lifecycle::Lifecycle,
    journeys: &[super::samples::Journey],
    end: &str,
    leave_out: Option<&str>,
) -> Option<Rework> {
    let mut off = journeys
        .iter()
        .filter(|journey| Some(journey.item.as_str()) != leave_out)
        .filter_map(|journey| {
            let (first, last) = (journey.visits.first()?, journey.last()?);
            if last.stage != end || last.end.is_some() {
                return None;
            }
            let path = super::route::stages(lifecycle, &first.stage, end)?;
            Some(
                journey
                    .finished()
                    .filter(|stay| !path.contains(&stay.stage))
                    .map(|stay| stay.seconds)
                    .sum::<i64>(),
            )
        })
        .collect::<Vec<_>>();
    off.sort_unstable();
    (off.len() >= MIN_SAMPLES).then(|| Rework {
        samples: off.len(),
        low: percentile(&off, 25),
        median: percentile(&off, 50),
        high: percentile(&off, 75),
    })
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::implements;

    use super::*;

    fn stay(item: &str, stage: &str, seconds: i64) -> Stay {
        Stay {
            item: item.to_owned(),
            stage: stage.to_owned(),
            seconds,
        }
    }

    #[test]
    #[implements("FR-083-AC-2")]
    fn median_and_quartiles_interpolate() {
        let stays = [10, 20, 30, 40, 50]
            .iter()
            .map(|seconds| stay("T", "Building", *seconds))
            .collect::<Vec<_>>();
        let found = stages(&stays, None);
        let building = &found["Building"];
        assert_eq!(building.median_seconds, Some(30));
        assert_eq!(building.low_seconds, Some(20));
        assert_eq!(building.high_seconds, Some(40));
        assert_eq!(building.samples, 5);
    }

    #[test]
    #[implements("FR-083-AC-2")]
    fn too_few_stays_give_a_reason_not_a_number() {
        let stays = vec![stay("A", "InReview", 5), stay("B", "InReview", 9)];
        let found = stages(&stays, None);
        let review = &found["InReview"];
        assert_eq!(review.median_seconds, None);
        assert!(review.no_estimate.as_deref().unwrap().contains("needs 3"));
        assert!(
            of(&found, "Fixing")
                .no_estimate
                .unwrap()
                .contains("no finished stay")
        );
    }

    #[test]
    fn leaving_an_item_out_removes_its_stays() {
        let stays = vec![
            stay("A", "S", 1),
            stay("B", "S", 2),
            stay("C", "S", 3),
            stay("D", "S", 100),
        ];
        assert_eq!(stages(&stays, Some("D"))["S"].median_seconds, Some(2));
        assert_eq!(median(&[]), None);
    }
}

#[cfg(test)]
mod path_tests {
    use ix_trace_rs::implements;

    use super::*;

    fn stays_of(stage: &str, seconds: &[i64]) -> Vec<Stay> {
        seconds
            .iter()
            .enumerate()
            .map(|(at, seconds)| Stay {
                item: format!("{stage}{at}"),
                stage: stage.to_owned(),
                seconds: *seconds,
            })
            .collect()
    }

    #[test]
    #[implements("FR-083-AC-2")]
    fn a_leading_stage_with_thin_history_is_no_estimate_and_one_never_seen_is_the_lane_wait() {
        let path = vec!["A".to_owned(), "B".to_owned()];
        let mut stays = stays_of("B", &[10, 20, 30]);
        // No stay was ever recorded in A: it is the wait for a lane and counts as zero.
        let known = stages(&stays, None);
        let total = path_total(&known, &path).unwrap();
        assert_eq!((total.queued, total.median), (1, 20));
        // Two stays in A is thin history and is reported, not projected as zero.
        stays.extend(stays_of("A", &[5, 6]));
        let reason = path_total(&stages(&stays, None), &path).unwrap_err();
        assert!(reason.contains("2 finished stay(s) in A"), "{reason}");
    }
}
