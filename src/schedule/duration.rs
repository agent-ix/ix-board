// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! ISO 8601 durations as the declared records spell them.

use chrono::{Days, Months, NaiveDate};

/// A duration: calendar part (years and months, weeks and days) and a clock part.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IsoDuration {
    months: u32,
    days: u64,
    seconds: u64,
}

impl IsoDuration {
    /// Parses `P1Y2M3W4DT5H6M7S`. Positive, at least one part; the time part is refused when
    /// `allow_time` is false, because a review is dated by the day.
    ///
    /// # Errors
    ///
    /// The text is not a positive duration of the allowed form.
    pub fn parse(text: &str, allow_time: bool) -> Result<Self, String> {
        let bad = || format!("`{text}` is not a positive ISO 8601 duration");
        let body = text.strip_prefix('P').ok_or_else(bad)?;
        let (date_part, time_part) = match body.split_once('T') {
            Some((date, time)) if allow_time && !time.is_empty() => (date, time),
            Some(_) => return Err(bad()),
            None => (body, ""),
        };
        let mut out = Self::default();
        for (number, unit) in parts(date_part).ok_or_else(bad)? {
            match unit {
                'Y' => out.months = add(out.months, number.checked_mul(12)).ok_or_else(bad)?,
                'M' => out.months = add(out.months, Some(number)).ok_or_else(bad)?,
                'W' => out.days += u64::from(number) * 7,
                'D' => out.days += u64::from(number),
                _ => return Err(bad()),
            }
        }
        for (number, unit) in parts(time_part).ok_or_else(bad)? {
            let factor = match unit {
                'H' => 3600,
                'M' => 60,
                'S' => 1,
                _ => return Err(bad()),
            };
            out.seconds += u64::from(number) * factor;
        }
        if out == Self::default() {
            return Err(bad());
        }
        Ok(out)
    }

    /// The date `self` after `date`: years and months first, a missing day becoming the last
    /// day of the month, then weeks and days. `None` on overflow.
    #[must_use]
    pub fn after_date(self, date: NaiveDate) -> Option<NaiveDate> {
        date.checked_add_months(Months::new(self.months))?
            .checked_add_days(Days::new(self.days))
    }

    /// `seconds` plus this duration's days and clock part; `None` when it has months.
    #[must_use]
    pub fn after_seconds(self, seconds: i64) -> Option<i64> {
        if self.months != 0 {
            return None;
        }
        let span = self
            .days
            .checked_mul(86_400)?
            .checked_add(self.seconds)?;
        seconds.checked_add(i64::try_from(span).ok()?)
    }
}

fn add(a: u32, b: Option<u32>) -> Option<u32> {
    a.checked_add(b?)
}

/// `12D3W` as `[(12,'D'), (3,'W')]`; `None` when a number or a unit is missing.
fn parts(text: &str) -> Option<Vec<(u32, char)>> {
    let mut out = Vec::new();
    let mut digits = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            out.push((digits.parse().ok()?, ch));
            digits.clear();
        }
    }
    digits.is_empty().then_some(out)
}
