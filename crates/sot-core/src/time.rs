//! Caller-supplied wall-clock time and pure civil-date helpers.
//!
//! `sot-core` never reads the system clock. The host converts its OS clock
//! into [`Now`] values and the engine works only with what it is given.

use serde::{Deserialize, Serialize};

/// Seconds in a civil day. Timezone and DST changes are the caller's concern.
pub const SECS_PER_DAY: i64 = 86_400;

/// A logical budget day: the local civil date shifted so that the day starts
/// at `reset_hour` instead of midnight, counted in days since 1970-01-01.
///
/// Day 0 is 1970-01-01. With `reset_hour = 4`, local time 03:59 still belongs
/// to the previous `DayKey`; 04:00 starts the next one.
pub type DayKey = i64;

/// A local wall-clock timestamp with one-second resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDateTime {
    /// Proleptic Gregorian year.
    pub year: i32,
    /// Month, 1..=12.
    pub month: u8,
    /// Day of month, 1..=31.
    pub day: u8,
    /// Hour, 0..=23.
    pub hour: u8,
    /// Minute, 0..=59.
    pub minute: u8,
    /// Second, 0..=59.
    pub second: u8,
}

impl LocalDateTime {
    /// Converts a Unix timestamp and a UTC offset (seconds east of UTC) into
    /// local wall-clock components.
    ///
    /// ```
    /// use sot_core::LocalDateTime;
    ///
    /// let ist = LocalDateTime::from_unix(0, 5 * 3600 + 30 * 60);
    /// assert_eq!((ist.year, ist.month, ist.day, ist.hour, ist.minute), (1970, 1, 1, 5, 30));
    /// ```
    pub fn from_unix(unix: i64, utc_offset_secs: i32) -> Self {
        let local_secs = unix.saturating_add(i64::from(utc_offset_secs));
        let days = local_secs.div_euclid(SECS_PER_DAY);
        let secs = local_secs.rem_euclid(SECS_PER_DAY);
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month,
            day,
            hour: (secs / 3600) as u8,
            minute: ((secs % 3600) / 60) as u8,
            second: (secs % 60) as u8,
        }
    }

    fn day_number(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }
}

/// The clock reading for one engine tick.
///
/// `unix` drives interval arithmetic (cooldowns, snoozes, recency checks);
/// `local` drives logical days, weekdays and quiet hours. The two are supplied
/// together so the engine never needs a timezone database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    unix: i64,
    local: LocalDateTime,
}

impl Now {
    /// Builds a `Now` from a Unix timestamp and already-resolved local
    /// wall-clock components.
    pub const fn new(unix: i64, local: LocalDateTime) -> Self {
        Self { unix, local }
    }

    /// Builds a `Now` from a Unix timestamp and a UTC offset in seconds east
    /// of UTC (for example `19800` for UTC+05:30).
    pub fn from_unix(unix: i64, utc_offset_secs: i32) -> Self {
        Self::new(unix, LocalDateTime::from_unix(unix, utc_offset_secs))
    }

    /// Builds a `Now` from local wall-clock components, deriving `unix` by
    /// treating the given wall clock as UTC.
    ///
    /// This is intended for tests and for callers in a zero-offset zone. A
    /// host with both an OS UTC timestamp and a local time should use
    /// [`Now::new`] or [`Now::from_unix`]. Components must be in range.
    pub fn at(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Self {
        let local = LocalDateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        };
        let unix = local
            .day_number()
            .saturating_mul(SECS_PER_DAY)
            .saturating_add(i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second));
        Self::new(unix, local)
    }

    /// Unix timestamp in seconds.
    pub const fn unix(self) -> i64 {
        self.unix
    }

    /// Local wall-clock components.
    pub const fn local(self) -> LocalDateTime {
        self.local
    }

    /// Minutes since local midnight, 0..=1439.
    pub fn minute_of_day(self) -> u16 {
        u16::from(self.local.hour) * 60 + u16::from(self.local.minute)
    }

    /// Local weekday of the civil date.
    pub fn weekday(self) -> Weekday {
        weekday_of_day(self.local.day_number())
    }

    /// The logical budget day containing this instant for the given reset hour.
    pub fn logical_day(self, reset_hour: u8) -> DayKey {
        let civil_day = self.local.day_number();
        if self.local.hour < reset_hour {
            civil_day - 1
        } else {
            civil_day
        }
    }
}

/// Day of week, Monday first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    /// Monday.
    Mon,
    /// Tuesday.
    Tue,
    /// Wednesday.
    Wed,
    /// Thursday.
    Thu,
    /// Friday.
    Fri,
    /// Saturday.
    Sat,
    /// Sunday.
    Sun,
}

impl Weekday {
    /// All seven days in index order (Monday first).
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    /// Index of the day, Monday = 0 through Sunday = 6.
    pub const fn index(self) -> u8 {
        self as u8
    }
}

/// A set of weekdays stored as a seven-bit mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Weekdays(u8);

impl Weekdays {
    /// Every day of the week.
    pub const ALL: Weekdays = Weekdays(0b0111_1111);

    /// Builds a set from day values (duplicates are ignored).
    pub fn from_days(days: &[Weekday]) -> Self {
        let mut mask = 0u8;
        for day in days {
            mask |= 1 << day.index();
        }
        Self(mask)
    }

    /// Returns true when `day` is part of the set.
    pub const fn contains(self, day: Weekday) -> bool {
        self.0 & (1 << day.index()) != 0
    }

    /// Returns true when no day is selected.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns the seven-bit mask (bit 0 = Monday … bit 6 = Sunday).
    pub const fn to_mask(self) -> u8 {
        self.0
    }

    /// Builds a set from a seven-bit mask, or `None` when empty or above
    /// `0x7f`.
    pub const fn from_mask(mask: u8) -> Option<Self> {
        if mask == 0 || mask > 0b0111_1111 {
            None
        } else {
            Some(Self(mask))
        }
    }

    /// Iterates the selected weekdays in Monday-first order.
    pub fn days(self) -> impl Iterator<Item = Weekday> {
        Weekday::ALL
            .into_iter()
            .filter(move |day| self.contains(*day))
    }
}

/// Weekday of a logical day number (1970-01-01 was a Thursday).
///
/// Total for every `i64`, including extreme values restored from snapshots.
pub fn weekday_of_day(day: DayKey) -> Weekday {
    match (day.rem_euclid(7) + 3).rem_euclid(7) {
        0 => Weekday::Mon,
        1 => Weekday::Tue,
        2 => Weekday::Wed,
        3 => Weekday::Thu,
        4 => Weekday::Fri,
        5 => Weekday::Sat,
        _ => Weekday::Sun,
    }
}

/// Formats a logical day as `YYYY-MM-DD` (the civil date on which that budget
/// day starts).
pub fn day_label(day: DayKey) -> String {
    let (year, month, date) = civil_from_days(day);
    format!("{year:04}-{month:02}-{date:02}")
}

/// Parses a 24-hour `HH:MM` clock time into minutes since midnight.
///
/// The hour may have one or two digits; the minute must have exactly two.
/// Surrounding whitespace is ignored.
pub(crate) fn parse_hhmm(input: &str) -> Option<u16> {
    let (hour, minute) = input.trim().split_once(':')?;
    if hour.is_empty() || hour.len() > 2 || minute.len() != 2 {
        return None;
    }
    if !hour.bytes().all(|b| b.is_ascii_digit()) || !minute.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let hour: u16 = hour.parse().ok()?;
    let minute: u16 = minute.parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some(hour * 60 + minute)
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
///
/// Howard Hinnant's `days_from_civil` algorithm; total for every input.
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = i64::from(month) + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`]: `(year, month, day)` for a day number.
///
/// Day numbers are clamped to roughly +/- 273,000 years so that arbitrary
/// snapshot values cannot overflow the intermediate arithmetic.
fn civil_from_days(days: i64) -> (i32, u8, u8) {
    let z = days.clamp(-100_000_000, 100_000_000) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i64::from(month <= 2);
    (year as i32, month as u8, day as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Now {
        Now::at(year, month, day, hour, minute, second)
    }

    #[test]
    fn civil_round_trip_across_eras_and_leap_years() {
        let dates = [
            (1970, 1, 1),
            (1969, 12, 31),
            (2000, 2, 29),
            (2024, 2, 29),
            (2026, 1, 12),
            (2026, 12, 31),
            (2100, 3, 1),
            (1900, 1, 1),
            (1600, 2, 29),
        ];
        for (y, m, d) in dates {
            let days = days_from_civil(y, m, d);
            assert_eq!(civil_from_days(days), (y, m, d), "{y}-{m}-{d}");
            assert_eq!(days_from_civil(y, m, d), days);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1970, 1, 2), 1);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 1, 1), 10_957);
    }

    #[test]
    fn weekdays_match_known_dates() {
        assert_eq!(weekday_of_day(days_from_civil(1970, 1, 1)), Weekday::Thu);
        assert_eq!(weekday_of_day(days_from_civil(1969, 12, 31)), Weekday::Wed);
        assert_eq!(weekday_of_day(days_from_civil(2000, 2, 29)), Weekday::Tue);
        assert_eq!(weekday_of_day(days_from_civil(2026, 1, 12)), Weekday::Mon);
        assert_eq!(weekday_of_day(days_from_civil(2026, 1, 17)), Weekday::Sat);
        assert_eq!(weekday_of_day(days_from_civil(2026, 1, 18)), Weekday::Sun);
        assert_eq!(weekday_of_day(days_from_civil(2026, 1, 19)), Weekday::Mon);
        assert_eq!(day_label(days_from_civil(2026, 1, 12)), "2026-01-12");
        assert_eq!(day_label(0), "1970-01-01");
    }

    #[test]
    fn local_time_from_unix_honors_offsets() {
        let ist = LocalDateTime::from_unix(0, 19_800);
        assert_eq!(
            ist,
            LocalDateTime {
                year: 1970,
                month: 1,
                day: 1,
                hour: 5,
                minute: 30,
                second: 0
            }
        );
        let est = LocalDateTime::from_unix(0, -18_000);
        assert_eq!(
            est,
            LocalDateTime {
                year: 1969,
                month: 12,
                day: 31,
                hour: 19,
                minute: 0,
                second: 0
            }
        );
        let now = Now::from_unix(1_768_176_000, 19_800); // 2026-01-12 00:00:00 UTC
        assert_eq!(now.unix(), 1_768_176_000);
        assert_eq!(now.local().day, 12);
        assert_eq!(now.local().hour, 5);
        assert_eq!(now.local().minute, 30);
        assert_eq!(now.weekday(), Weekday::Mon);
    }

    #[test]
    fn logical_day_and_minute_of_day() {
        let before = at(2026, 1, 13, 3, 59, 59);
        let boundary = at(2026, 1, 13, 4, 0, 0);
        assert_eq!(before.logical_day(4), days_from_civil(2026, 1, 12));
        assert_eq!(boundary.logical_day(4), days_from_civil(2026, 1, 13));
        assert_ne!(before.logical_day(4), boundary.logical_day(4));
        // reset_hour 0 never shifts the civil date.
        assert_eq!(
            at(2026, 1, 13, 0, 0, 0).logical_day(0),
            days_from_civil(2026, 1, 13)
        );
        // reset_hour 23 puts 22:59 into the previous logical day.
        assert_eq!(
            at(2026, 1, 13, 22, 59, 59).logical_day(23),
            days_from_civil(2026, 1, 12)
        );
        assert_eq!(
            at(2026, 1, 13, 23, 0, 0).logical_day(23),
            days_from_civil(2026, 1, 13)
        );
        assert_eq!(at(2026, 1, 13, 22, 30, 0).minute_of_day(), 22 * 60 + 30);
    }

    #[test]
    fn unix_derivation_matches_known_timestamp() {
        // 2026-01-12 00:00:00 UTC.
        assert_eq!(at(2026, 1, 12, 0, 0, 0).unix(), 1_768_176_000);
        assert_eq!(at(1970, 1, 1, 0, 0, 0).unix(), 0);
    }

    #[test]
    fn parse_hhmm_accepts_valid_and_rejects_invalid() {
        assert_eq!(parse_hhmm("00:00"), Some(0));
        assert_eq!(parse_hhmm("4:05"), Some(245));
        assert_eq!(parse_hhmm(" 22:30 "), Some(1350));
        assert_eq!(parse_hhmm("23:59"), Some(1439));
        for bad in [
            "", "24:00", "22:60", "22:3", "123:00", "ab:cd", "22-30", "22:30:00", "-1:00", "22:",
        ] {
            assert_eq!(parse_hhmm(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn weekdays_mask() {
        let weekdays = Weekdays::from_days(&[Weekday::Mon, Weekday::Wed, Weekday::Mon]);
        assert!(weekdays.contains(Weekday::Mon));
        assert!(!weekdays.contains(Weekday::Tue));
        assert!(weekdays.contains(Weekday::Wed));
        assert!(!weekdays.contains(Weekday::Sun));
        assert!(!weekdays.is_empty());
        for day in Weekday::ALL {
            assert!(Weekdays::ALL.contains(day));
        }
        assert!(Weekdays::from_days(&[]).is_empty());
    }

    #[test]
    fn weekday_masks_round_trip_and_reject_invalid_values() {
        let weekdays = Weekdays::from_days(&[Weekday::Mon, Weekday::Wed, Weekday::Sun]);
        let mask = weekdays.to_mask();
        assert_eq!(mask, 0b0100_0101);
        assert_eq!(Weekdays::from_mask(mask), Some(weekdays));
        assert_eq!(Weekdays::ALL.to_mask(), 0x7f);
        assert_eq!(Weekdays::from_mask(0x7f), Some(Weekdays::ALL));
        assert_eq!(Weekdays::from_mask(0), None);
        assert_eq!(Weekdays::from_mask(0x80), None);
        assert_eq!(Weekdays::from_mask(0xff), None);
        let days: Vec<Weekday> = weekdays.days().collect();
        assert_eq!(days, [Weekday::Mon, Weekday::Wed, Weekday::Sun]);
    }
}
