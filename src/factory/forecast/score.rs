// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The score of one item in an issued forecast (FR-091).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Finish, Issued, archive::Span};
use crate::factory::{
    error::{FactoryError, FactoryErrorCode},
    model::{ItemId, Timestamp},
};

const FORMAT: &str = "forecast-score/1";
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const WEEK_MS: i64 = 7 * DAY_MS;
const NOMINAL_INTERVAL_COVERAGE_BASIS_POINTS: u16 = 8_000;

/// Minimum mature items required before a lead-time band reports accuracy figures.
pub const MIN_SCORED: usize = 5;

/// The lead-time band used to aggregate a score.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeadTimeBand {
    /// Less than one day from cutoff to finish.
    UnderOneDay,
    /// At least one day and up to one week from cutoff to finish.
    OneToSevenDays,
    /// More than one week from cutoff to finish.
    OverSevenDays,
}

/// Whether the band's sample supports an accuracy figure.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoreStatus {
    /// The band has enough matured items for accuracy figures.
    Scored,
    /// The band is below the configured minimum sample count.
    NotEnoughScored,
}

impl LeadTimeBand {
    /// In increasing order.
    pub(super) const ALL: [Self; 3] =
        [Self::UnderOneDay, Self::OneToSevenDays, Self::OverSevenDays];

    /// The longest lead time in it.
    pub(super) fn end(self) -> Option<i64> {
        match self {
            Self::UnderOneDay => Some(DAY_MS - 1),
            Self::OneToSevenDays => Some(WEEK_MS),
            Self::OverSevenDays => None,
        }
    }

    #[implements("FR-091-AC-9")]
    pub(super) fn of(lead_time_ms: i64) -> Self {
        if lead_time_ms < DAY_MS {
            Self::UnderOneDay
        } else if lead_time_ms <= WEEK_MS {
            Self::OneToSevenDays
        } else {
            Self::OverSevenDays
        }
    }
}

/// Accuracy figures for one lead-time band.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeadTimeSummary {
    /// The band.
    pub band: LeadTimeBand,
    /// Mature scored items in this band.
    pub sample_count: usize,
    /// Whether this band meets [`MIN_SCORED`].
    pub enough_scored: bool,
    /// Explicit result when accuracy figures are withheld.
    pub status: ScoreStatus,
    /// Nominal interval coverage of the issued forecast ranges (80%).
    pub nominal_interval_coverage_basis_points: u16,
    /// Median absolute error in milliseconds, absent below [`MIN_SCORED`].
    pub median_absolute_error_ms: Option<u64>,
    /// The same without the correction, absent when no forecast in the band was corrected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncorrected_median_absolute_error_ms: Option<u64>,
    /// Interval coverage in basis points (80% is 8000), absent below [`MIN_SCORED`].
    pub interval_coverage_basis_points: Option<u16>,
}

/// The derived scoreboard for issued forecasts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scoreboard {
    /// Individual computed scores; none are persisted.
    pub scores: Vec<ForecastScore>,
    /// Summaries in increasing lead-time order.
    pub bands: Vec<LeadTimeSummary>,
}

/// The immutable range compared with the recorded finish, and the result of that comparison.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastScore {
    /// Wire format.
    #[serde(deserialize_with = "read_format")]
    pub format: String,
    /// The issued forecast this score belongs to.
    pub forecast_id: crate::factory::model::ForecastId,
    /// The item that finished.
    pub item: ItemId,
    /// The latest observation used by the issued forecast.
    pub cutoff: Timestamp,
    /// The range copied unchanged from the issued forecast.
    pub range: Span,
    /// The range before the correction, of a forecast that was corrected (FR-103).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncorrected: Option<Span>,
    /// Recorded finish time in Unix milliseconds.
    pub actual_ms: i64,
    /// Signed error in milliseconds (`actual - median`).
    pub error_ms: i64,
    /// Absolute error in milliseconds.
    pub absolute_error_ms: u64,
    /// Whether the actual finish fell in the issued range, including its endpoints.
    pub within_range: bool,
    /// Time from the forecast's observation cutoff to the recorded finish, in milliseconds.
    pub lead_time_ms: i64,
}

#[implements("FR-089-AC-1", "FR-091-AC-9")]
fn read_format<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    if value != FORMAT {
        return Err(serde::de::Error::custom("expected forecast-score/1"));
    }
    Ok(value)
}

/// Scores a recorded finish against one unchanged issued range.
///
/// Items with no issued range cannot be scored and return `None`.
#[implements("FR-091-AC-9", "FR-091-AC-11")]
pub fn score(
    issued: &Issued,
    item: &ItemId,
    actual: Timestamp,
) -> Result<Option<ForecastScore>, FactoryError> {
    let Some(Finish::Range { range, .. }) = issued.items.get(item) else {
        return Ok(None);
    };
    let error_ms = difference(actual.millis(), range.median_ms, "forecast error")?;
    let lead_time_ms = difference(
        actual.millis(),
        issued.cutoff.millis(),
        "forecast lead time",
    )?;
    Ok(Some(ForecastScore {
        format: FORMAT.into(),
        forecast_id: issued.id.clone(),
        item: item.clone(),
        cutoff: issued.cutoff,
        range: *range,
        uncorrected: issued.uncorrected.get(item).copied(),
        actual_ms: actual.millis(),
        error_ms,
        absolute_error_ms: error_ms.unsigned_abs(),
        within_range: (range.low_ms..=range.high_ms).contains(&actual.millis()),
        lead_time_ms,
    }))
}

#[implements("FR-091-AC-9")]
fn difference(end: i64, start: i64, name: &str) -> Result<i64, FactoryError> {
    i64::try_from(i128::from(end) - i128::from(start)).map_err(|_| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            format!("{name} does not fit in milliseconds"),
        )
    })
}

/// Groups unique matured scores by lead time and suppresses accuracy below `MIN_SCORED`.
#[must_use]
#[implements("FR-091-AC-9", "FR-091-AC-10")]
pub fn scoreboard(scores: impl IntoIterator<Item = ForecastScore>) -> Scoreboard {
    let mut unique = BTreeMap::new();
    for score in scores {
        unique
            .entry((score.forecast_id.clone(), score.item.clone()))
            .or_insert(score);
    }
    let scores: Vec<_> = unique.into_values().collect();
    let mut grouped: BTreeMap<LeadTimeBand, Vec<&ForecastScore>> = BTreeMap::new();
    for score in &scores {
        grouped
            .entry(LeadTimeBand::of(score.lead_time_ms))
            .or_default()
            .push(score);
    }
    let bands = LeadTimeBand::ALL
        .into_iter()
        .map(|band| {
            let items = grouped.remove(&band).unwrap_or_default();
            let enough_scored = items.len() >= MIN_SCORED;
            let corrected = items.iter().any(|score| score.uncorrected.is_some());
            let uncorrected_median_absolute_error_ms = (enough_scored && corrected).then(|| {
                let mut errors: Vec<_> = items
                    .iter()
                    .map(|score| {
                        let range = score.uncorrected.unwrap_or(score.range);
                        score.actual_ms.abs_diff(range.median_ms)
                    })
                    .collect();
                errors.sort_unstable();
                median_u64(&errors)
            });
            let (median_absolute_error_ms, interval_coverage_basis_points) = if enough_scored {
                let mut absolute = items
                    .iter()
                    .map(|score| score.absolute_error_ms)
                    .collect::<Vec<_>>();
                absolute.sort_unstable();
                let median = median_u64(&absolute);
                let covered = items.iter().filter(|score| score.within_range).count();
                let basis_points = ((covered as u128 * 10_000 + items.len() as u128 / 2)
                    / items.len() as u128) as u16;
                (Some(median), Some(basis_points))
            } else {
                (None, None)
            };
            LeadTimeSummary {
                band,
                sample_count: items.len(),
                enough_scored,
                status: if enough_scored {
                    ScoreStatus::Scored
                } else {
                    ScoreStatus::NotEnoughScored
                },
                nominal_interval_coverage_basis_points: NOMINAL_INTERVAL_COVERAGE_BASIS_POINTS,
                median_absolute_error_ms,
                uncorrected_median_absolute_error_ms,
                interval_coverage_basis_points,
            }
        })
        .collect();
    Scoreboard { scores, bands }
}

#[implements("FR-091-AC-9")]
pub(super) fn median_u64(sorted: &[u64]) -> u64 {
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        ((u128::from(sorted[middle - 1]) + u128::from(sorted[middle])) / 2) as u64
    } else {
        sorted[middle]
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use ix_trace_rs::trace;

    use super::*;
    use crate::factory::{
        forecast::Availability,
        model::{Coverage, ForecastId, ProgramId, Resource},
    };

    fn issued() -> Issued {
        let item = ItemId::new("ticket-a").unwrap();
        Issued {
            format: "forecast-issued/1".into(),
            id: ForecastId::new("forecast-a").unwrap(),
            program: ProgramId::new("P").unwrap(),
            plan_revision: 4,
            cutoff: Timestamp::from_millis(10_000).unwrap(),
            as_of: Timestamp::from_millis(11_000).unwrap(),
            model_version: 1,
            seed: 17,
            runs: 1000,
            resources: vec![Availability {
                resource: Resource::Lane,
                name: "code".into(),
                coverage: Coverage::Known(1),
                source: "test".into(),
                basis: None,
            }],
            order: vec![item.clone()],
            items: BTreeMap::from([(
                item,
                Finish::Range {
                    range: Span {
                        low_ms: 20_000,
                        median_ms: 30_000,
                        high_ms: 40_000,
                    },
                    samples: 3,
                    chain: vec![],
                },
            )]),
            chain: vec![],
            operations: vec![],
            uncorrected: Default::default(),
            pace_ms: None,
            track: Vec::new(),
            starts: BTreeMap::new(),
            workers: None,
            build_times: Vec::new(),
            goals: vec![],
            targets: vec![],
            scenario: None,
        }
    }

    #[test]
    #[trace("FR-091-AC-9", "FR-091-AC-11")]
    fn scores_the_unchanged_issued_range_and_cutoff() {
        let issued = issued();
        let item = ItemId::new("ticket-a").unwrap();
        let scored = score(&issued, &item, Timestamp::from_millis(35_000).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(scored.range.median_ms, 30_000);
        assert_eq!(scored.cutoff, issued.cutoff);
        assert_eq!(scored.error_ms, 5_000);
        assert_eq!(scored.absolute_error_ms, 5_000);
        assert!(scored.within_range);
        assert_eq!(scored.lead_time_ms, 25_000);
        assert_eq!(
            issued.items[&item],
            Finish::Range {
                range: scored.range,
                samples: 3,
                chain: vec![],
            }
        );
    }

    #[test]
    #[trace("FR-091-AC-9")]
    fn early_finish_has_negative_error_and_range_endpoints_are_inclusive() {
        let issued = issued();
        let item = ItemId::new("ticket-a").unwrap();
        let early = score(&issued, &item, Timestamp::from_millis(19_999).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(early.error_ms, -10_001);
        assert_eq!(early.absolute_error_ms, 10_001);
        assert!(!early.within_range);

        for finish in [20_000, 40_000] {
            assert!(
                score(&issued, &item, Timestamp::from_millis(finish).unwrap())
                    .unwrap()
                    .unwrap()
                    .within_range
            );
        }
    }

    #[test]
    #[trace("FR-091-AC-1")]
    fn an_item_without_an_issued_range_is_not_scored() {
        let mut issued = issued();
        let item = ItemId::new("ticket-a").unwrap();
        issued.items.insert(
            item.clone(),
            Finish::NoEstimate {
                code: FactoryErrorCode::Payload,
                reason: "insufficient samples".into(),
                found: 1,
                needed: 3,
            },
        );
        assert!(
            score(&issued, &item, Timestamp::from_millis(35_000).unwrap())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    #[trace("FR-089-AC-1", "FR-091-AC-9")]
    fn score_contract_rejects_unknown_fields_and_formats() {
        let issued = issued();
        let item = ItemId::new("ticket-a").unwrap();
        let expected = score(&issued, &item, Timestamp::from_millis(35_000).unwrap())
            .unwrap()
            .unwrap();
        let value = serde_json::to_value(expected.clone()).unwrap();
        assert_eq!(
            serde_json::from_value::<ForecastScore>(value.clone()).unwrap(),
            expected
        );

        let mut unknown = value.clone();
        unknown["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<ForecastScore>(unknown).is_err());

        let mut wrong_format = value;
        wrong_format["format"] = serde_json::json!("forecast-score/2");
        assert!(serde_json::from_value::<ForecastScore>(wrong_format).is_err());
    }

    #[test]
    #[trace("FR-091-AC-9", "FR-091-AC-10", "FR-103-AC-7")]
    fn scoreboard_groups_by_lead_time_and_hides_thin_bands() {
        let issued = issued();
        let item = ItemId::new("ticket-a").unwrap();
        let mut scores = Vec::new();
        for offset in 0..MIN_SCORED {
            let mut forecast = issued.clone();
            forecast.id = ForecastId::new(format!("forecast-{offset}")).unwrap();
            forecast.cutoff = Timestamp::from_millis(10_000 - offset as i64).unwrap();
            scores.push(
                score(&forecast, &item, Timestamp::from_millis(35_000).unwrap())
                    .unwrap()
                    .unwrap(),
            );
        }
        let mut thin = issued;
        thin.id = ForecastId::new("forecast-thin").unwrap();
        thin.cutoff = Timestamp::from_millis(35_000 - 2 * DAY_MS).unwrap();
        scores.push(
            score(&thin, &item, Timestamp::from_millis(35_000).unwrap())
                .unwrap()
                .unwrap(),
        );
        scores.push(scores[0].clone());

        let mut corrected = scores.clone();
        for score in &mut corrected {
            score.uncorrected = Some(Span {
                median_ms: 20_000,
                ..score.range
            });
        }
        let band = &scoreboard(corrected).bands[0];
        assert_eq!(band.median_absolute_error_ms, Some(5_000));
        assert_eq!(band.uncorrected_median_absolute_error_ms, Some(15_000));

        let board = scoreboard(scores);
        assert_eq!(board.bands[0].uncorrected_median_absolute_error_ms, None);
        assert_eq!(board.scores.len(), MIN_SCORED + 1);
        let under_day = &board.bands[0];
        assert_eq!(under_day.sample_count, MIN_SCORED);
        assert!(under_day.enough_scored);
        assert_eq!(under_day.median_absolute_error_ms, Some(5_000));
        assert_eq!(under_day.interval_coverage_basis_points, Some(10_000));
        assert_eq!(under_day.nominal_interval_coverage_basis_points, 8_000);
        let one_to_seven = &board.bands[1];
        assert_eq!(one_to_seven.sample_count, 1);
        assert!(!one_to_seven.enough_scored);
        assert_eq!(one_to_seven.status, ScoreStatus::NotEnoughScored);
        assert_eq!(one_to_seven.median_absolute_error_ms, None);
        assert_eq!(one_to_seven.interval_coverage_basis_points, None);
    }

    #[test]
    #[trace("FR-091-AC-9")]
    fn lead_time_bands_include_one_day_and_seven_days_in_the_middle_band() {
        assert_eq!(LeadTimeBand::of(DAY_MS - 1), LeadTimeBand::UnderOneDay);
        assert_eq!(LeadTimeBand::of(DAY_MS), LeadTimeBand::OneToSevenDays);
        assert_eq!(LeadTimeBand::of(WEEK_MS), LeadTimeBand::OneToSevenDays);
        assert_eq!(LeadTimeBand::of(WEEK_MS + 1), LeadTimeBand::OverSevenDays);
    }
}
