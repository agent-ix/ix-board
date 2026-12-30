// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the error of earlier forecasts says about the next one (FR-103).

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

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
/// A shorter lead time than this says nothing about how long work takes.
const LEAST_MS: i64 = 15 * 60 * 1000;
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
    /// The median lead time of the items compared, when there are enough.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_lead_ms: Option<u64>,
    /// What each lead time is multiplied by, in basis points.
    pub shift_basis_points: u32,
    /// What each range is widened by, in basis points.
    pub widen_basis_points: u32,
}

impl Track {
    /// Whether there are enough items for a correction.
    pub fn corrects(&self) -> bool {
        self.items >= self.needed
    }
}

/// What became of an item by the cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Outcome {
    Finished(Timestamp),
    Open,
    /// Cancelled, or without a known time.
    Untold,
}

/// One forecast of an item as today's samples would make it, in times after its schedule origin.
struct Case {
    range: Span,
    actual: i64,
    inside: bool,
}

impl Case {
    fn ratio(&self) -> u64 {
        let ratio = i128::from(self.actual) * ONE / i128::from(self.range.median_ms.max(1));
        u64::try_from(ratio).unwrap_or(u64::MAX)
    }
}

/// A stretch of lead times: where it starts, where that moves to, and what each later moment is
/// multiplied by, in basis points.
type Stretch = (i128, i128, i128);

/// The correction of each lead time. Without enough items it changes nothing.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Correction {
    origin: i64,
    pub track: Vec<Track>,
    curve: Vec<Stretch>,
    /// Bookings and the operations that have one, whose times stay.
    pub booked: BTreeSet<ItemId>,
}

impl Correction {
    /// Compare the earlier forecasts of the same kind with what happened.
    ///
    /// An item counts once in each band, with its first forecast there. It counts only when the time to
    /// the end of its range has passed twice, finished or not: before that, the early finishes would
    /// come without the late ones. Finished work also changes the samples, so an earlier forecast is
    /// first taken to the `pace` of today's; otherwise the same error would count twice.
    #[implements(
        "FR-103-AC-1",
        "FR-103-AC-2",
        "FR-103-AC-4",
        "FR-103-AC-7",
        "FR-103-AC-8"
    )]
    pub(super) fn learn(
        earlier: &[&Issued],
        as_of: Timestamp,
        pace: Option<i64>,
        outcome: impl Fn(&Issued, &ItemId) -> Outcome,
    ) -> Self {
        let as_of = as_of.millis();
        let mut earlier: Vec<_> = earlier
            .iter()
            .filter(|forecast| forecast.as_of.millis() < as_of)
            .collect();
        earlier.sort_by_key(|forecast| (forecast.as_of, &forecast.id));
        let mut firsts = BTreeMap::new();
        for forecast in earlier {
            let from = forecast.as_of.millis();
            let paces = pace
                .zip(forecast.pace_ms)
                .filter(|(now, then)| *now > 0 && *then > 0);
            let lead = |ms: i64| {
                let lead = i128::from(ms.saturating_sub(from).max(0));
                let lead = paces.map_or(lead, |(now, then)| {
                    lead * i128::from(now) / i128::from(then)
                });
                i64::try_from(lead).unwrap_or(i64::MAX)
            };
            for (item, finish) in &forecast.items {
                let Finish::Range { range: given, .. } = finish else {
                    continue;
                };
                let raw = forecast.uncorrected.get(item).unwrap_or(given);
                let range = Span {
                    low_ms: lead(raw.low_ms),
                    median_ms: lead(raw.median_ms),
                    high_ms: lead(raw.high_ms),
                };
                if range.median_ms < LEAST_MS {
                    continue;
                }
                if let Entry::Vacant(first) =
                    firsts.entry((LeadTimeBand::of(range.median_ms), item))
                {
                    let end = given.high_ms.max(raw.high_ms).saturating_sub(from);
                    first.insert((*forecast, *given, range, end));
                }
            }
        }
        let mut cases = BTreeMap::<_, Vec<_>>::new();
        for ((band, item), (forecast, given, range, end)) in firsts {
            let from = forecast.as_of.millis();
            if from.saturating_add(end.saturating_mul(2)) > as_of {
                continue;
            }
            let (actual, finished) = match outcome(forecast, item) {
                Outcome::Finished(at) if at.millis() > from => (at.millis(), true),
                Outcome::Open => (as_of, false),
                // An end before the forecast was only not known yet.
                Outcome::Finished(_) | Outcome::Untold => continue,
            };
            cases.entry(band).or_default().push(Case {
                range,
                actual: actual - from,
                inside: finished && (given.low_ms..=given.high_ms).contains(&actual),
            });
        }
        let track = LeadTimeBand::ALL.map(|band| {
            let of = cases.get(&band).map_or(&[][..], Vec::as_slice);
            let middle = |mut all: Vec<u64>| {
                all.sort_unstable();
                median_u64(&all)
            };
            let enough = of.len() >= NEEDED;
            Track {
                band,
                items: of.len(),
                inside: of.iter().filter(|case| case.inside).count(),
                needed: NEEDED,
                median_lead_ms: enough
                    .then(|| middle(of.iter().map(|case| case.range.median_ms as u64).collect())),
                shift_basis_points: if enough {
                    let shift = i128::from(middle(of.iter().map(Case::ratio).collect()));
                    points(shift.clamp(SHIFT.0, SHIFT.1))
                } else {
                    points(ONE)
                },
                widen_basis_points: points(ONE),
            }
        });
        let mut correction = Self::new(as_of, track.into());
        for index in 0..correction.track.len() {
            let of = cases.get(&correction.track[index].band);
            if let Some(of) = of.filter(|of| of.len() >= NEEDED) {
                correction.track[index].widen_basis_points = points(correction.widening(of));
            }
        }
        correction
    }

    pub(super) fn new(origin: i64, track: Vec<Track>) -> Self {
        Self {
            origin,
            curve: curve(&track),
            track,
            booked: BTreeSet::new(),
        }
    }

    /// A correction with the same factors for each lead time.
    #[cfg(test)]
    pub(super) fn of_all(origin: i64, shift: u32, widen: u32) -> Self {
        let track = LeadTimeBand::ALL.map(|band| Track {
            band,
            items: NEEDED,
            inside: 0,
            needed: NEEDED,
            median_lead_ms: None,
            shift_basis_points: shift,
            widen_basis_points: widen,
        });
        Self::new(origin, track.into())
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

    /// Whether any lead time has enough items.
    pub(super) fn corrects(&self) -> bool {
        self.track.iter().any(Track::corrects)
    }

    fn lead(&self, ms: i64) -> i64 {
        ms.saturating_sub(self.origin).max(0)
    }

    /// A lead time after the shift.
    #[implements("FR-103-AC-5")]
    fn shifted(&self, lead: i64) -> i128 {
        let lead = i128::from(lead.max(0));
        let of = self.curve.iter().rev().find(|(from, ..)| *from <= lead);
        of.map_or(lead, |(from, to, by)| to + (lead - from) * by / ONE)
    }

    fn of(&self, median: i64) -> Option<&Track> {
        let band = LeadTimeBand::of(self.lead(median));
        self.track.iter().find(|track| track.band == band)
    }

    fn at(&self, lead: i128) -> i64 {
        i64::try_from(i128::from(self.origin) + lead.max(0)).unwrap_or(i64::MAX)
    }

    /// The ends of an item in each replay, shifted, and widened around their median. A range that is
    /// narrower than what the widening was found with is spread to that first, by the order of the ends.
    #[implements("FR-103-AC-3")]
    pub(super) fn ends(&self, ends: &[i64]) -> Vec<i64> {
        let mut order: Vec<_> = (0..ends.len()).collect();
        order.sort_by_key(|run| (ends[*run], *run));
        let Some(last) = ends.len().checked_sub(1) else {
            return Vec::new();
        };
        let middle = last / 2;
        let median = ends[order[middle]];
        let center = self.shifted(self.lead(median));
        let track = self.of(median).filter(|track| track.corrects());
        let widen = track.map_or(ONE, |track| i128::from(track.widen_basis_points));
        let side = track.map_or(0, |_| center / SIDE);
        let mut moved = vec![0; ends.len()];
        for (rank, run) in order.into_iter().enumerate() {
            let off = self.shifted(self.lead(ends[run])) - center;
            // One side reaches from the median to the 10th or the 90th percentile.
            let ranks = rank as i128 - middle as i128;
            let least = side * ranks * 10 / (4 * last.max(1) as i128);
            let off = match ranks.signum() {
                -1 => off.min(least),
                1 => off.max(least),
                _ => off,
            };
            moved[run] = self.at(center + off * widen / ONE);
        }
        moved
    }

    /// How a start with this median moves, for an item whose finish has that one.
    pub(super) fn start(&self, median: i64, finish: i64) -> impl Fn(i64) -> i64 + '_ {
        let center = self.shifted(self.lead(median));
        let track = self.of(finish);
        let widen = track.map_or(ONE, |track| i128::from(track.widen_basis_points));
        move |ms| self.at(center + (self.shifted(self.lead(ms)) - center) * widen / ONE)
    }

    /// The waits that led to a date, at the shifted times.
    pub(super) fn told(&self, mut chain: Vec<Binding>) -> Vec<Binding> {
        if self.corrects() {
            for wait in chain
                .iter_mut()
                .filter(|wait| !self.booked.contains(&wait.on))
            {
                wait.until_ms = self.at(self.shifted(self.lead(wait.until_ms)));
            }
        }
        chain
    }
}

/// How lead times move. A band with enough items is multiplied by its shift around the median of its
/// items. One without them keeps its distances and starts where the shorter one ends. A date never
/// comes to stand before or on an earlier one.
#[implements("FR-103-AC-5")]
fn curve(track: &[Track]) -> Vec<Stretch> {
    let (mut from, mut to) = (0_i128, 0_i128);
    let mut curve = Vec::new();
    for track in track {
        let shift = i128::from(track.shift_basis_points);
        let mut by = ONE;
        if let Some(middle) = track.median_lead_ms.map(i128::from).filter(|m| *m > from) {
            let rise = (middle * shift / ONE - to).max((middle - from) / 4);
            curve.push((from, to, rise * ONE / (middle - from)));
            (from, to, by) = (middle, to + rise, shift);
        } else if track.corrects() {
            by = shift;
        }
        curve.push((from, to, by));
        if let Some(end) = track.band.end().map(i128::from) {
            to += (end - from) * by / ONE;
            from = end;
        }
    }
    curve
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

    /// What items teach whose range was `range` and that finished after `actual` hours.
    fn taught(range: [i64; 3], actual: &[i64]) -> Correction {
        let items: Vec<_> = names(actual.len())
            .into_iter()
            .map(|n| (n, range))
            .collect();
        let forecast = issued("f", 0, &items);
        Correction::learn(&[&forecast], at(NOW), None, |_, item| {
            Outcome::Finished(at(actual[nth(item)]))
        })
    }

    fn nth(item: &ItemId) -> usize {
        item.as_str()["item-".len()..].parse().unwrap()
    }

    fn day(correction: &Correction) -> Track {
        correction.track[0]
    }

    fn factors(track: Track) -> (u32, u32) {
        (track.shift_basis_points, track.widen_basis_points)
    }

    const NOW: i64 = 10_000;

    /// Where the 10th, 50th and 90th percentile of these ends go, in hours after the forecast.
    fn range(correction: &Correction, ends: [i64; 11]) -> [f64; 3] {
        let ends = correction.ends(&ends.map(|hours| (NOW + hours) * HOUR));
        let mut ends = ends
            .iter()
            .map(|ms| (ms - NOW * HOUR) as f64 / HOUR as f64)
            .collect::<Vec<_>>();
        ends.sort_by(f64::total_cmp);
        [ends[1], ends[5], ends[9]]
    }

    #[test]
    #[trace("FR-103-AC-1", "FR-103-AC-2")]
    fn ten_items_that_took_twice_as_long_double_the_lead_time_and_nine_change_nothing() {
        let learned = taught([8, 10, 12], &[20; 10]);
        let track = day(&learned);
        assert_eq!((track.items, track.inside, track.needed), (10, 0, 10));
        assert_eq!(track.median_lead_ms, Some(10 * HOUR as u64));
        assert_eq!(factors(track), (20_000, 10_000));
        let ends = [3, 4, 4, 5, 5, 5, 5, 6, 6, 7, 9];
        assert_eq!(range(&learned, ends), [8.0, 10.0, 14.0]);

        let few = taught([8, 10, 12], &[20; 9]);
        let track = day(&few);
        assert_eq!(
            (track.items, track.needed, track.median_lead_ms),
            (9, 10, None)
        );
        assert_eq!(factors(track), (10_000, 10_000));
        assert!(!few.corrects());
        assert_eq!(range(&few, ends), [4.0, 5.0, 7.0]);
        assert_eq!(range(&few, [5; 11]), [5.0; 3]);

        // One forecast that was far off does not decide, and no shift goes beyond four.
        let far = day(&taught([8, 10, 12], &[900; 10]));
        assert_eq!(factors(far), (40_000, 100_000));
        let one = day(&taught(
            [8, 10, 12],
            &[10, 10, 10, 10, 10, 10, 10, 10, 10, 900],
        ));
        assert_eq!((factors(one), one.inside), ((10_000, 10_000), 9));
    }

    #[test]
    #[trace("FR-103-AC-3")]
    fn a_range_that_holds_too_seldom_is_widened_until_it_would_hold_eight_of_ten() {
        let learned = taught([8, 10, 12], &[9, 9, 10, 10, 11, 6, 4, 14, 15, 20]);
        // The third largest distance is five hours, at two hours to each side.
        assert_eq!((day(&learned).items, day(&learned).inside), (10, 5));
        assert_eq!(factors(day(&learned)), (10_000, 25_000));
        let ends = [8, 8, 9, 9, 10, 10, 10, 11, 11, 12, 12];
        assert_eq!(range(&learned, ends), [5.0, 10.0, 15.0]);
        // No date comes before the forecast.
        assert_eq!(
            range(&learned, [1, 1, 5, 9, 9, 10, 10, 11, 11, 12, 12])[0],
            0.0
        );

        // A range without width is given one that holds them.
        let points = taught([10; 3], &[9, 9, 9, 9, 9, 11, 11, 11, 11, 11]);
        assert_eq!(factors(day(&points)), (10_000, 20_000));
        assert_eq!(range(&points, [10; 11]), [9.0, 10.0, 11.0]);
    }

    #[test]
    #[trace("FR-103-AC-4")]
    fn an_item_counts_once_in_a_band_and_only_when_twice_its_range_has_passed() {
        let range = |name: &str| (name.to_owned(), [8, 10, 12]);
        let mut all = ["done", "open", "cancelled", "known"].map(range).to_vec();
        // It was as good as done.
        all.push(("ready".to_owned(), [0; 3]));
        let forecasts = [
            issued("f1", 0, &all),
            issued("f2", 5, &all),
            issued("f3", 10, &all),
            issued("late", 80, &[range("done"), range("new")]),
        ];
        let seen = std::cell::RefCell::new(Vec::new());
        let newest_first: Vec<_> = forecasts.iter().rev().collect();
        let learned = Correction::learn(&newest_first, at(100), None, |forecast, item| {
            seen.borrow_mut().push(format!("{} {item}", forecast.id));
            match item.as_str() {
                "done" => Outcome::Finished(at(9)),
                // It had finished before the forecast, and the log told it later.
                "known" => Outcome::Finished(at(0)),
                "open" => Outcome::Open,
                "cancelled" => Outcome::Untold,
                other => panic!("{other} came with its range"),
            }
        });
        seen.borrow_mut().sort();
        assert_eq!(
            *seen.borrow(),
            ["f1 cancelled", "f1 done", "f1 known", "f1 open"]
        );
        assert_eq!((day(&learned).items, day(&learned).inside), (2, 1));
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
        let forecast = issued("f", 0, &items);
        let learned = Correction::learn(&[&forecast], at(NOW), None, |_, item| {
            // Short work took three times as long, that of some days half of its time.
            Outcome::Finished(at([30, 50, 200][nth(item) / 10]))
        });
        let shifts: Vec<_> = learned.track.iter().map(|t| t.shift_basis_points).collect();
        assert_eq!(shifts, [30_000, 5_000, 10_000]);
        let dates: Vec<_> = (0..400)
            .map(|hours| learned.shifted(hours * HOUR))
            .collect();
        assert!(dates.windows(2).all(|pair| pair[0] < pair[1]));
        let hour = i128::from(HOUR);
        // Half of a hundred hours would come before what a day has moved to.
        assert_eq!([10, 100, 200].map(|lead| dates[lead] / hour), [30, 90, 200]);

        // A lead time without a record keeps its distances after one that is four times as long.
        let learned = taught([8, 10, 12], &[40; 10]);
        let [a, b, c] = [30, 48, 90].map(|hours| learned.shifted(hours * HOUR));
        assert_eq!((b - a, c - b), (18 * hour, 42 * hour));
        assert!(a > 96 * hour);
    }

    #[test]
    #[trace("FR-103-AC-7", "FR-103-AC-8")]
    fn a_forecast_learns_from_the_ranges_before_the_correction_at_the_pace_of_today() {
        let items: Vec<_> = names(10).into_iter().map(|n| (n, [16, 20, 24])).collect();
        let mut forecast = issued("f", 0, &items);
        let before = Span {
            low_ms: 8 * HOUR,
            median_ms: 10 * HOUR,
            high_ms: 12 * HOUR,
        };
        forecast.uncorrected = forecast
            .items
            .keys()
            .map(|item| (item.clone(), before))
            .collect();
        forecast.pace_ms = Some(3 * HOUR);
        let learn = |pace: i64| {
            let pace = Some(pace * HOUR);
            day(&Correction::learn(&[&forecast], at(100), pace, |_, _| {
                Outcome::Finished(at(20))
            }))
        };
        assert_eq!((learn(3).inside, factors(learn(3))), (10, (20_000, 10_000)));
        // The samples have learned of the slow work since.
        assert_eq!((learn(6).inside, factors(learn(6))), (10, (10_000, 10_000)));
    }
}
