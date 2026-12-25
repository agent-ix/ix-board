// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! How well the stage estimates predicted journeys that finished: each is predicted from every
//! other journey's stays, and compared with how long it took.

use crate::plan::lifecycle::Lifecycle;

use super::estimate::{self, Stay, median};
use super::model::Backtest;
use super::route;
use super::samples::Journey;

/// What the backtest found, and how many finished journeys it could not predict.
pub struct Result {
    /// The figures.
    pub backtest: Backtest,
    /// Journeys that finished at the usual end but crossed a stage no other journey measured.
    pub skipped: usize,
}

/// Predicts each journey that reached `end` from the first state it was seen in.
#[must_use]
pub fn run(lifecycle: &Lifecycle, journeys: &[Journey], stays: &[Stay], end: &str) -> Result {
    let mut signed = Vec::new();
    let mut absolute = Vec::new();
    let mut within = 0;
    let mut skipped = 0;
    for journey in journeys {
        let (Some(first), Some(last)) = (journey.visits.first(), journey.last()) else {
            continue;
        };
        if last.stage != end || last.end.is_some() || std::ptr::eq(first, last) {
            continue;
        }
        let actual = last.start - first.start;
        let known = estimate::stages(stays, Some(&journey.item));
        let allowance = estimate::rework(lifecycle, journeys, end, Some(&journey.item));
        let predicted = route::stages(lifecycle, &first.stage, end)
            .and_then(|path| estimate::path_total(&known, &path).ok());
        let Some(total) = predicted else {
            skipped += 1;
            continue;
        };
        let (low, mid, high) = (
            total.low + allowance.map_or(0, |r| r.low),
            total.median + allowance.map_or(0, |r| r.median),
            total.high + allowance.map_or(0, |r| r.high),
        );
        signed.push(mid - actual);
        absolute.push((mid - actual).abs());
        within += usize::from((low..=high).contains(&actual));
    }
    let samples = signed.len();
    Result {
        skipped,
        backtest: Backtest {
            samples,
            median_abs_error_seconds: median(&absolute),
            median_signed_error_seconds: median(&signed),
            within_range: within,
            no_estimate: (samples == 0).then(|| {
                format!(
                    "no finished journey could be predicted ({skipped} reached {end} but crossed a stage with too few stays)"
                )
            }),
        },
    }
}
