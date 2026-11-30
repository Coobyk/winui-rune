//! Pure Rust Gregorian date and time types used by the WinUI pickers.
//!
//! The arithmetic is a proleptic Gregorian implementation of Howard Hinnant's
//! civil-calendar conversion algorithms. It needs no external date/time crate and
//! correctly handles leap years, month lengths, negative astronomical years, and
//! Sunday-based calendar grids.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const MONTH_SHORT_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A calendar date in the proleptic Gregorian calendar.
///
/// `month` is one-based (`1` is January) and `day` is one-based. Use [`WinUiDate::try_new`]
/// when constructing from untrusted input; [`WinUiDate::new`] panics on invalid input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WinUiDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl WinUiDate {
    /// Creates a valid Gregorian date.
    ///
    /// Panics when `month` is outside `1..=12` or `day` is outside that month's days.
    /// Use [`WinUiDate::try_new`] for a non-panicking form.
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        Self::try_new(year, month, day)
            .unwrap_or_else(|| panic!("invalid Gregorian date {year:04}-{month:02}-{day:02}"))
    }

    /// Creates a Gregorian date, returning `None` when the fields are invalid.
    pub fn try_new(year: i32, month: u8, day: u8) -> Option<Self> {
        Self::is_valid(year, month, day).then_some(Self { year, month, day })
    }

    /// Returns whether the fields form a valid proleptic Gregorian date.
    pub fn is_valid(year: i32, month: u8, day: u8) -> bool {
        (1..=12).contains(&month) && day >= 1 && day <= Self::days_in_month(year, month)
    }

    /// Gregorian leap-year rule: divisible by 4, except centuries unless divisible by 400.
    pub const fn is_leap_year(year: i32) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }

    /// Number of days in `month` of `year`; invalid months return `0`.
    pub fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Day of week with `0 = Sunday` through `6 = Saturday`.
    pub fn weekday(self) -> u8 {
        // 1970-01-01 (civil day zero) was a Thursday. Offsetting by four therefore
        // makes the modulo result Sunday-based.
        (self.to_unix_days() + 4).rem_euclid(7) as u8
    }

    /// Full English month name, for example `"November"`.
    pub fn month_name(self) -> &'static str {
        Self::month_name_for(self.month)
    }

    /// Full English month name for a one-based month number.
    pub fn month_name_for(month: u8) -> &'static str {
        MONTH_NAMES
            .get(usize::from(month.saturating_sub(1)))
            .copied()
            .filter(|_| (1..=12).contains(&month))
            .unwrap_or("Unknown")
    }

    /// Abbreviated English month name, for example `"Nov"`.
    pub fn month_short_name(self) -> &'static str {
        Self::month_short_name_for(self.month)
    }

    /// Abbreviated English month name for a one-based month number.
    pub fn month_short_name_for(month: u8) -> &'static str {
        MONTH_SHORT_NAMES
            .get(usize::from(month.saturating_sub(1)))
            .copied()
            .filter(|_| (1..=12).contains(&month))
            .unwrap_or("???")
    }

    /// The same day-of-month one month earlier, clamped to the prior month's length.
    pub fn prev_month(self) -> Self {
        self.shift_months(-1)
    }

    /// The same day-of-month one month later, clamped to the next month's length.
    pub fn next_month(self) -> Self {
        self.shift_months(1)
    }

    /// Shifts by whole months, clamping the day when the destination month is shorter.
    ///
    /// For example, January 31 plus one month becomes February 28 or 29.
    pub fn shift_months(self, delta_months: i32) -> Self {
        let zero_based =
            i64::from(self.year) * 12 + i64::from(self.month - 1) + i64::from(delta_months);
        let year = zero_based.div_euclid(12) as i32;
        let month = zero_based.rem_euclid(12) as u8 + 1;
        let day = self.day.min(Self::days_in_month(year, month));
        Self { year, month, day }
    }

    /// The `(year, month)` pair `delta_months` away, useful for calendar navigation.
    pub fn shifted_month(year: i32, month: u8, delta_months: i32) -> (i32, u8) {
        let zero_based =
            i64::from(year) * 12 + i64::from(month.saturating_sub(1)) + i64::from(delta_months);
        (
            zero_based.div_euclid(12) as i32,
            zero_based.rem_euclid(12) as u8 + 1,
        )
    }

    /// Adds signed calendar days using exact Gregorian civil-date arithmetic.
    pub fn add_days(self, delta_days: i32) -> Self {
        let (year, month, day) = civil_from_unix_days(self.to_unix_days() + i64::from(delta_days));
        Self { year, month, day }
    }

    /// Days since the Unix epoch (`1970-01-01`) in the proleptic Gregorian calendar.
    pub fn to_unix_days(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// Converts days since the Unix epoch back into a Gregorian date.
    pub fn from_unix_days(days: i64) -> Self {
        let (year, month, day) = civil_from_unix_days(days);
        Self { year, month, day }
    }

    /// Current UTC civil date, computed without external date/time dependencies.
    ///
    /// This type intentionally does not use an operating-system timezone crate, preserving the
    /// crate's `#![forbid(unsafe_code)]` implementation without adding external dependencies.
    /// As a result, `today()` is exactly the UTC civil date, not the observer's local calendar
    /// date. Around midnight UTC those can differ. Applications that know their local UTC offset
    /// should use [`WinUiDate::today_with_utc_offset_minutes`] instead.
    ///
    /// Controls remain fully deterministic when tests pass explicit `.today(...)` values;
    /// this constructor is a convenience for application use.
    pub fn today() -> Self {
        Self::today_utc()
    }

    /// Current UTC civil date.
    ///
    /// This is the exact value returned by [`WinUiDate::today`]. See that method's
    /// documentation for the important local-timezone caveat.
    pub fn today_utc() -> Self {
        Self::today_with_utc_offset_minutes(0)
    }

    /// Current civil date at a fixed UTC offset supplied by the application.
    ///
    /// `offset_minutes` is the local offset east of UTC: for example, use `330` for UTC+05:30,
    /// `-300` for UTC-05:00, and `0` for UTC. The offset is applied to the current Unix
    /// timestamp before converting it to a civil date, so callers with an accurate local offset
    /// get their exact local "today" even around midnight UTC.
    ///
    /// The operating system is not queried for the timezone or for daylight-saving rules;
    /// applications that need those rules should obtain the current offset from their preferred
    /// timezone facility and pass it here.
    pub fn today_with_utc_offset_minutes(offset_minutes: i32) -> Self {
        date_from_unix_seconds_with_utc_offset(unix_seconds_now(), offset_minutes)
    }

    /// Sunday-start 6 x 7 grid for `year`/`month`, including leading and trailing
    /// dates from adjacent months. Every returned slice position is a real date.
    ///
    /// Panics when `month` is outside `1..=12`.
    pub fn month_grid(year: i32, month: u8) -> [Self; 42] {
        let first = Self::new(year, month, 1);
        let start = first.add_days(-i32::from(first.weekday()));
        let mut grid = [start; 42];
        for index in 1..42 {
            grid[index] = grid[index - 1].add_days(1);
        }
        grid
    }

    /// ISO-like stable date string: `YYYY-MM-DD`. Years outside four digits are sign-padded.
    pub fn format_iso(self) -> String {
        if (0..=9999).contains(&self.year) {
            format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
        } else {
            format!("{:+05}-{:02}-{:02}", self.year, self.month, self.day)
        }
    }

    /// Short picker display form, for example `"Nov 30, 2026"`.
    pub fn format_short(self) -> String {
        format!("{} {}, {}", self.month_short_name(), self.day, self.year)
    }

    /// Long picker display form, for example `"November 30, 2026"`.
    pub fn format_long(self) -> String {
        format!("{} {}, {}", self.month_name(), self.day, self.year)
    }

    /// Calendar header form, for example `"November 2026"`.
    pub fn format_month_year(year: i32, month: u8) -> String {
        format!("{} {}", Self::month_name_for(month), year)
    }
}

impl fmt::Display for WinUiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_iso())
    }
}

fn unix_seconds_now() -> i128 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i128,
        Err(error) => -(error.duration().as_secs() as i128),
    }
}

pub(super) fn date_from_unix_seconds_with_utc_offset(
    seconds: i128,
    offset_minutes: i32,
) -> WinUiDate {
    let shifted = seconds + i128::from(offset_minutes) * 60;
    WinUiDate::from_unix_days(shifted.div_euclid(86_400) as i64)
}

/// Days from civil date relative to `1970-01-01`, using Hinnant's `days_from_civil`.
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let mut y = i64::from(year);
    let m = i64::from(month);
    if m <= 2 {
        y -= 1;
    }
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9).rem_euclid(12);
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
fn civil_from_unix_days(days: i64) -> (i32, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if month <= 2 { 1 } else { 0 };
    (year as i32, month as u8, day as u8)
}

/// A time of day stored internally in 24-hour form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WinUiTime {
    pub hour: u8,
    pub minute: u8,
}

impl WinUiTime {
    /// Creates a valid 24-hour time.
    ///
    /// Panics when `hour > 23` or `minute > 59`; use [`WinUiTime::try_new`] for
    /// non-panicking validation.
    pub fn new(hour: u8, minute: u8) -> Self {
        Self::try_new(hour, minute).unwrap_or_else(|| panic!("invalid time {hour:02}:{minute:02}"))
    }

    /// Creates a valid 24-hour time, returning `None` for invalid fields.
    pub fn try_new(hour: u8, minute: u8) -> Option<Self> {
        (hour <= 23 && minute <= 59).then_some(Self { hour, minute })
    }

    /// Creates a time from 12-hour clock fields.
    ///
    /// `hour12` must be in `1..=12`; `pm` selects the afternoon/evening half-day.
    pub fn from_12h(hour12: u8, minute: u8, pm: bool) -> Self {
        Self::try_from_12h(hour12, minute, pm).unwrap_or_else(|| {
            panic!(
                "invalid 12-hour time {hour12}:{minute:02} {}",
                if pm { "PM" } else { "AM" }
            )
        })
    }

    /// Non-panicking form of [`WinUiTime::from_12h`].
    pub fn try_from_12h(hour12: u8, minute: u8, pm: bool) -> Option<Self> {
        if !(1..=12).contains(&hour12) || minute > 59 {
            return None;
        }
        let hour = match (hour12, pm) {
            (12, false) => 0,
            (12, true) => 12,
            (hour, false) => hour,
            (hour, true) => hour + 12,
        };
        Some(Self { hour, minute })
    }

    /// Hour in 12-hour clock form, in `1..=12`.
    pub fn hour_12(self) -> u8 {
        match self.hour % 12 {
            0 => 12,
            hour => hour,
        }
    }

    /// Whether the time is in the PM half-day (`12:00` through `23:59`).
    pub fn is_pm(self) -> bool {
        self.hour >= 12
    }

    /// Twelve-hour localized-control-style form, for example `"7:05 PM"`.
    pub fn format_12h(self) -> String {
        format!(
            "{}:{:02} {}",
            self.hour_12(),
            self.minute,
            if self.is_pm() { "PM" } else { "AM" }
        )
    }

    /// Twenty-four-hour zero-padded form, for example `"19:05"`.
    pub fn format_24h(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Returns a copy with a different 24-hour hour, preserving minutes.
    pub fn with_hour(self, hour: u8) -> Self {
        Self::new(hour, self.minute)
    }

    /// Returns a copy with a different minute, preserving the hour.
    pub fn with_minute(self, minute: u8) -> Self {
        Self::new(self.hour, minute)
    }

    /// Returns a copy with the PM flag applied in 12-hour semantics, preserving `hour_12`.
    pub fn with_pm(self, pm: bool) -> Self {
        Self::from_12h(self.hour_12(), self.minute, pm)
    }
}

impl fmt::Display for WinUiTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_24h())
    }
}
