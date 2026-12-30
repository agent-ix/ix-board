// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the error of earlier forecasts says about the next one (FR-103).

use std::collections::{BTreeMap, btree_map::Entry};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    Binding, Finish, Issued,
    archive::Span,
    score::{LeadTimeBand, median_u64},
};
use crate::factory::model::{ItemId, Timestamp};

/// How many items a band needs before its error corrects a forecast.
pub const NEEDED: usize = 10;

const ONE: i128 = 10_000;
/// A shift is at least a quarter and at most four.
const SHIFT: (i128, i128) = (ONE / 4, 4 * ONE);
const WIDEST: i128 = 10 * ONE;
/// The share of a lead time that a side of a range has at least.
const SIDE: i128 = 20;

/// How earlier forecasts of one lead time held, and what follows from it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    /// The lead time.
    pub band: LeadTimeBand,
    /// The items compared.
    pub items: usize,
    /// Those that finished inside the range they were given.
    pub inside: usize,
    /// How many are needed for a correction.
    pub needed: usize,
    /// What each lead time is multiplied by, in basis points.
    pub shift_basis_points: u32,
    /// What each range is widened by, in basis points.
    pub widen_basis_points: u32,
}

/// What became of an item by the cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Outcome {
    Finished(Timestamp),
    Open,
    /// Cancelled, or without a known time.
    Untold,
}

/// One forecast of an item, as times after its schedule origin.
struct Case {
    range: Span,
    actual: i64,
    inside: bool,
}

impl Case {
    fn ratio(&self) -> u64 {
        let ratio = i128::from(self.actual.max(0)) * ONE / i128::from(self.range.median_ms.max(1));
        u64::try_from(ratio).unwrap_or(u64::MAX)
    }
}

/// The correction of each lead time. Without enough items it changes nothing.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Correction {
    origin: i64,
    pub track: Vec<Track>,
}

impl Correction {
    /// Compare the earlier forecasts of the same kind with what happened.
    ///
    /// An item counts once in each band, with its first forecast there, and only after the end of its
    /// range. Otherwise the early finishes would come before the late ones.
    #[implements("FR-103-AC-1", "FR-103-AC-2", "FR-103-AC-4", "FR-103-AC-7")]
    pub(super) fn learn(
        earlier: &[&Issued],
        as_of: Timestamp,
        outcome: impl Fn(&Issued, &ItemId) -> Outcome,
    ) -> Self {
        let as_of = as_of.millis();
        let mut earlier: Vec<_> = earlier
            .iter()
            .filter(|f| f.as_of.millis() < as_of)
            .collect();
        earlier.sort_by_key(|forecast| (forecast.as_of, &forecast.id));
        let mut firsts = BTreeMap::new();
        for forecast in earlier {
            for (item, finish) in &forecast.items {
                let Finish::Range { range: given, .. } = finish else {
                    continue;
                };
                let range = forecast.uncorrected.get(item).unwrap_or(given);
                let band = LeadTimeBand::of(range.median_ms - forecast.as_of.millis());
                if let Entry::Vacant(first) = firsts.entry((band, item)) {
                    first.insert((*forecast, *given, *range));
                }
            }
        }
        let mut cases = BTreeMap::<_, Vec<_>>::new();
        for ((band, item), (forecast, given, range)) in firsts {
            if given.high_ms.max(range.high_ms) >= as_of {
                continue;
            }
            let (actual, finished) = match outcome(forecast, item) {
                Outcome::Finished(at) => (at.millis(), true),
                Outcome::Open => (as_of, false),
                Outcome::Untold => continue,
            };
            let after = |ms: i64| ms - forecast.as_of.millis();
            cases.entry(band).or_default().push(Case {
                range: Span {
                    low_ms: after(range.low_ms),
                    median_ms: after(range.median_ms),
                    high_ms: after(range.high_ms),
                },
                actual: after(actual),
                inside: finished && (given.low_ms..=given.high_ms).contains(&actual),
            });
        }
        let track = LeadTimeBand::ALL.map(|band| {
            let of = cases.get(&band).map_or(&[][..], Vec::as_slice);
            let mut ratios: Vec<_> = of.iter().map(Case::ratio).collect();
            ratios.sort_unstable();
            Track {
                band,
                items: of.len(),
                inside: of.iter().filter(|case| case.inside).count(),
                needed: NEEDED,
                shift_basis_points: if of.len() < NEEDED {
                    points(ONE)
                } else {
                    points(i128::from(median_u64(&ratios)).clamp(SHIFT.0, SHIFT.1))
                },
                widen_basis_points: points(ONE),
            }
        });
        let mut correction = Self {
            origin: 0,
            track: track.into(),
        };
        for index in 0..correction.track.len() {
            let of = cases.get(&correction.track[index].band);
            if let Some(of) = of.filter(|of| of.len() >= NEEDED) {
                correction.track[index].widen_basis_points = points(correction.widening(of));
            }
        }
        correction.origin = as_of;
        correction
    }

    /// The smallest factor with which 80 percent of the finishes fall in their range.
    #[implements("FR-103-AC-3")]
    fn widening(&self, cases: &[Case]) -> i128 {
        let mut needed: Vec<_> = cases
            .iter()
            .map(|case| {
                let [low, median, high] =
                    [case.range.low_ms, case.range.median_ms, case.range.high_ms]
                        .map(|ms| self.shifted(ms));
                let off = i128::from(case.actual) - median;
                let side = if off < 0 { median - low } else { high - median };
                let side = side.max(median / SIDE).max(1);
                (off.abs() * ONE + side - 1) / side
            })
            .collect();
        needed.sort_unstable();
        let enough = (needed.len() * 8).div_ceil(10);
        needed[enough - 1].clamp(ONE, WIDEST)
    }

    fn of(&self, lead: i128) -> Option<&Track> {
        let band = LeadTimeBand::of(i64::try_from(lead).unwrap_or(i64::MAX));
        self.track.iter().find(|track| track.band == band)
    }

    /// A lead time times the shift of its band. The end of a shorter band is never later.
    #[implements("FR-103-AC-5")]
    fn shifted(&self, lead: i64) -> i128 {
        let lead = i128::from(lead.max(0));
        let by = |lead: i128, track: &Track| lead * i128::from(track.shift_basis_points) / ONE;
        let shorter = self.track.iter().filter_map(|track| {
            let end = i128::from(track.band.end()?);
            (end < lead).then(|| by(end, track))
        });
        let own = self.of(lead).map_or(lead, |track| by(lead, track));
        shorter.fold(own, i128::max)
    }

    /// A correction with the same shift for each lead time, and this widening.
    #[cfg(test)]
    pub(super) fn of_all(origin: i64, shift: u32, widen: u32) -> Self {
        let track = LeadTimeBand::ALL.map(|band| Track {
            band,
            items: NEEDED,
            inside: 0,
            needed: NEEDED,
            shift_basis_points: shift,
            widen_basis_points: widen,
        });
        Self {
            origin,
            track: track.into(),
        }
    }

    /// Whether any lead time has enough items.
    pub(super) fn corrects(&self) -> bool {
        self.track.iter().any(|track| track.items >= track.needed)
    }

    /// How the times of an item with this median move.
    pub(super) fn around(&self, median: i64) -> impl Fn(i64) -> i64 + '_ {
        let lead = median.saturating_sub(self.origin).max(0);
        let middle = self.shifted(lead);
        let track = self.of(i128::from(lead));
        let widen = track.map_or(ONE, |track| i128::from(track.widen_basis_points));
        move |ms| {
            let off = self.shifted(ms.saturating_sub(self.origin)) - middle;
            self.at((middle + off * widen / ONE).max(0))
        }
    }

    fn at(&self, lead: i128) -> i64 {
        i64::try_from(i128::from(self.origin) + lead).unwrap_or(i64::MAX)
    }

    /// The waits that led to a date, at the shifted times.
    pub(super) fn told(&self, mut chain: Vec<Binding>) -> Vec<Binding> {
        if self.corrects() {
            for wait in &mut chain {
                wait.until_ms = self.at(self.shifted(wait.until_ms.saturating_sub(self.origin)));
            }
        }
        chain
    }
}

fn points(value: i128) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;
    use serde_json::json;

    use super::*;

    const HOUR: i64 = 60 * 60 * 1000;
    const DAY: i64 = 24 * HOUR;

    fn at(hours: i64) -> Timestamp {
        Timestamp::from_millis(hours * HOUR).unwrap()
    }

    /// A forecast of these items, each `low`, `median` and `high` hours after it.
    fn issued(id: &str, as_of: i64, items: &[(String, [i64; 3])]) -> Issued {
        let items: BTreeMap<_, _> = items
            .iter()
            .map(|(item, range)| {
                let [low, median, high] = range.map(|hours| (as_of + hours) * HOUR);
                let range = json!({"low_ms":low, "median_ms":median, "high_ms":high});
                let finish = json!({"kind":"range", "range":range, "samples":3, "chain":[]});
                (item, finish)
            })
            .collect();
        serde_json::from_value(json!({
            "format":"forecast-issued/1", "id":id, "program":"P", "plan_revision":1,
            "cutoff":at(as_of), "as_of":at(as_of), "model_version":3, "seed":1, "runs":1000,
            "resources":[], "order":[], "items":items, "chain":[]
        }))
        .unwrap()
    }

    fn names(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("item-{n}")).collect()
    }

    /// What `count` items teach whose range was `range` and that finished after `actual` hours.
    fn taught(range: [i64; 3], actual: &[i64]) -> Correction {
        let items: Vec<_> = names(actual.len())
            .into_iter()
            .map(|n| (n, range))
            .collect();
        Correction::learn(&[&issued("f", 0, &items)], at(10_000), |_, item| {
            let nth: usize = item.as_str()["item-".len()..].parse().unwrap();
            Outcome::Finished(at(actual[nth]))
        })
    }

    fn track(correction: &Correction, band: LeadTimeBand) -> Track {
        *correction
            .track
            .iter()
            .find(|track| track.band == band)
            .unwrap()
    }

    #[test]
    #[trace("FR-103-AC-1", "FR-103-AC-2")]
    fn ten_items_that_took_twice_as_long_double_the_lead_time_and_nine_change_nothing() {
        let learned = taught([8, 10, 12], &[20; 10]);
        let day = track(&learned, LeadTimeBand::UnderOneDay);
        assert_eq!((day.items, day.inside, day.needed), (10, 0, 10));
        assert_eq!(
            (day.shift_basis_points, day.widen_basis_points),
            (20_000, 10_000)
        );
        let moved = learned.around((10_000 + 5) * HOUR);
        assert_eq!(moved((10_000 + 5) * HOUR), (10_000 + 10) * HOUR);
        assert_eq!(moved((10_000 + 4) * HOUR), (10_000 + 8) * HOUR);
        assert_eq!(moved(10_000 * HOUR), 10_000 * HOUR);

        let few = taught([8, 10, 12], &[20; 9]);
        let day = track(&few, LeadTimeBand::UnderOneDay);
        assert_eq!(
            (day.items, day.needed, day.shift_basis_points),
            (9, 10, 10_000)
        );
        assert!(!few.corrects());

        // One forecast that was far off does not decide, and no shift goes beyond four.
        let far = track(&taught([8, 10, 12], &[900; 10]), LeadTimeBand::UnderOneDay);
        assert_eq!(
            (far.shift_basis_points, far.widen_basis_points),
            (40_000, 100_000)
        );
        let one = taught([8, 10, 12], &[10, 10, 10, 10, 10, 10, 10, 10, 10, 900]);
        let one = track(&one, LeadTimeBand::UnderOneDay);
        assert_eq!(
            (one.shift_basis_points, one.widen_basis_points),
            (10_000, 10_000)
        );
        assert_eq!(one.inside, 9);
    }

    #[test]
    #[trace("FR-103-AC-3")]
    fn a_range_that_holds_too_seldom_is_widened_until_it_would_hold_eight_of_ten() {
        let learned = taught([8, 10, 12], &[9, 9, 10, 10, 11, 6, 4, 14, 15, 20]);
        let day = track(&learned, LeadTimeBand::UnderOneDay);
        // The third largest distance is five hours, at two hours to each side.
        assert_eq!((day.items, day.inside), (10, 5));
        assert_eq!(
            (day.shift_basis_points, day.widen_basis_points),
            (10_000, 25_000)
        );
        let moved = learned.around((10_000 + 10) * HOUR);
        assert_eq!(moved((10_000 + 10) * HOUR), (10_000 + 10) * HOUR);
        assert_eq!(moved((10_000 + 12) * HOUR), (10_000 + 15) * HOUR);
        // No date comes before the forecast.
        assert_eq!(moved((10_000 + 5) * HOUR), 10_000 * HOUR);
    }

    #[test]
    #[trace("FR-103-AC-4")]
    fn an_item_counts_once_in_a_band_and_only_after_the_end_of_its_range() {
        let range = |name: &str| (name.to_owned(), [8, 10, 12]);
        let all = [range("done"), range("open"), range("cancelled")];
        let forecasts = [
            issued("f1", 0, &all),
            issued("f2", 5, &all),
            issued("f3", 10, &all),
            issued("late", 95, &[range("done"), range("new")]),
        ];
        let seen = std::cell::RefCell::new(Vec::new());
        let learned = Correction::learn(
            &forecasts.iter().rev().collect::<Vec<_>>(),
            at(100),
            |forecast, item| {
                seen.borrow_mut().push(format!("{} {item}", forecast.id));
                match item.as_str() {
                    "done" => Outcome::Finished(at(9)),
                    "open" => Outcome::Open,
                    "cancelled" => Outcome::Untold,
                    other => panic!("{other} has not reached the end of its range"),
                }
            },
        );
        seen.borrow_mut().sort();
        assert_eq!(*seen.borrow(), ["f1 cancelled", "f1 done", "f1 open"]);
        let day = track(&learned, LeadTimeBand::UnderOneDay);
        assert_eq!((day.items, day.inside), (2, 1));
    }

    #[test]
    #[trace("FR-103-AC-5")]
    fn a_later_date_stays_later_across_lead_times() {
        let mut items = Vec::new();
        for (from, range) in [
            (0, [8, 10, 12]),
            (10, [90, 100, 110]),
            (20, [190, 200, 210]),
        ] {
            items.extend((0..10).map(|n| (format!("item-{}", from + n), range)));
        }
        let learned = Correction::learn(&[&issued("f", 0, &items)], at(10_000), |_, item| {
            let nth: usize = item.as_str()["item-".len()..].parse().unwrap();
            // Short work took three times as long, a week's half of its time.
            Outcome::Finished(at([30, 50, 200][nth / 10]))
        });
        let shifts: Vec<_> = learned.track.iter().map(|t| t.shift_basis_points).collect();
        assert_eq!(shifts, [30_000, 5_000, 10_000]);
        let origin = 10_000 * HOUR;
        let moved = learned.around(origin + 3 * DAY);
        let dates: Vec<_> = (0..240).map(|hour| moved(origin + hour * HOUR)).collect();
        assert!(dates.is_sorted());
        // Two days would be one, and a day is already three.
        assert_eq!(dates[48], origin + 3 * (DAY - 1));
    }

    #[test]
    #[trace("FR-103-AC-7")]
    fn a_forecast_learns_from_the_ranges_before_the_correction() {
        let items: Vec<_> = names(10).into_iter().map(|n| (n, [16, 20, 24])).collect();
        let mut forecast = issued("f", 0, &items);
        forecast.uncorrected = names(10)
            .into_iter()
            .map(|name| {
                let range = Span {
                    low_ms: 8 * HOUR,
                    median_ms: 10 * HOUR,
                    high_ms: 12 * HOUR,
                };
                (ItemId::new(name).unwrap(), range)
            })
            .collect();
        let learned = Correction::learn(&[&forecast], at(100), |_, _| Outcome::Finished(at(20)));
        let day = track(&learned, LeadTimeBand::UnderOneDay);
        assert_eq!((day.inside, day.shift_basis_points), (10, 20_000));
    }
}
