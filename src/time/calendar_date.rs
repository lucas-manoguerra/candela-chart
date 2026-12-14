use core::{fmt, str::FromStr};

use jiff::civil::Date;
use thiserror::Error;

use super::CalendarKey;

/// A validated Gregorian calendar date, independent of any timezone.
///
/// The underlying calendar implementation is provided by Jiff and kept
/// private so the chart API does not expose a third-party date type.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CalendarDate(Date);

impl CalendarDate {
    /// Creates a date in the proleptic Gregorian calendar.
    ///
    /// The supported year range is 1 through 9,999.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, CalendarDateError> {
        if year == 0 || year > 9_999 {
            return Err(CalendarDateError);
        }

        let date = Date::new(year as i16, month as i8, day as i8).map_err(|_| CalendarDateError)?;

        Ok(Self(date))
    }

    pub fn year(self) -> u16 {
        self.0.year() as u16
    }

    pub fn month(self) -> u8 {
        self.0.month() as u8
    }

    pub fn day(self) -> u8 {
        self.0.day() as u8
    }

    pub(crate) fn format_with_pattern(self, pattern: &str) -> String {
        self.0.strftime(pattern).to_string()
    }

    pub(crate) fn calendar_key(self) -> CalendarKey {
        let week = self.0.iso_week_date();
        CalendarKey {
            year: self.0.year(),
            month: self.0.month(),
            day: self.0.day(),
            iso_week_year: week.year(),
            iso_week: week.week(),
            hour: None,
        }
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for CalendarDate {
    type Err = CalendarDateError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let date = value.parse::<Date>().map_err(|_| CalendarDateError)?;
        if !(1..=9_999).contains(&date.year()) {
            return Err(CalendarDateError);
        }
        Ok(Self(date))
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("invalid Gregorian calendar date or year outside 1..=9999")]
pub struct CalendarDateError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_leap_day_only_in_leap_years() {
        assert!(CalendarDate::new(2024, 2, 29).is_ok());
        assert!(CalendarDate::new(2023, 2, 29).is_err());
        assert!(CalendarDate::new(2000, 2, 29).is_ok());
        assert!(CalendarDate::new(1900, 2, 29).is_err());
    }

    #[test]
    fn rejects_invalid_month_day_and_year() {
        assert!(CalendarDate::new(2024, 0, 1).is_err());
        assert!(CalendarDate::new(2024, 13, 1).is_err());
        assert!(CalendarDate::new(2024, 4, 31).is_err());
        assert!(CalendarDate::new(0, 1, 1).is_err());
        assert!(CalendarDate::new(10_000, 1, 1).is_err());
    }

    #[test]
    fn exposes_validated_components() {
        let date = CalendarDate::new(2025, 12, 7).unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (2025, 12, 7));
    }

    #[test]
    fn parses_and_formats_iso_calendar_dates() {
        let date: CalendarDate = "2024-02-29".parse().unwrap();
        assert_eq!(date.to_string(), "2024-02-29");
        assert!("2023-02-29".parse::<CalendarDate>().is_err());
        assert!("0000-01-01".parse::<CalendarDate>().is_err());
    }
}
