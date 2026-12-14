use core::{fmt, str::FromStr};

use jiff::Timestamp;
use thiserror::Error;

use super::CalendarKey;

/// An absolute instant on the UTC timeline with nanosecond precision.
///
/// Jiff performs timestamp validation, parsing and timezone conversion
/// internally. Its types are intentionally not exposed by this public wrapper.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UtcTimestamp(Timestamp);

impl UtcTimestamp {
    /// Creates a timestamp from signed Unix milliseconds.
    pub fn from_unix_milliseconds(value: i64) -> Result<Self, TimestampError> {
        Timestamp::from_millisecond(value)
            .map(Self)
            .map_err(|_| TimestampError)
    }

    /// Creates a timestamp from signed Unix nanoseconds.
    pub fn from_unix_nanoseconds(value: i128) -> Result<Self, TimestampError> {
        Timestamp::from_nanosecond(value)
            .map(Self)
            .map_err(|_| TimestampError)
    }

    /// Returns the exact signed Unix timestamp in nanoseconds.
    pub fn as_unix_nanoseconds(self) -> i128 {
        self.0.as_nanosecond()
    }

    /// Returns whole Unix milliseconds, truncating any fractional millisecond.
    pub fn as_unix_milliseconds(self) -> i64 {
        self.0.as_millisecond()
    }

    /// Formats this instant in an IANA timezone, applying historical offsets
    /// and daylight-saving rules without changing the underlying instant.
    pub fn format_in_time_zone(self, time_zone: &str) -> Result<String, TimeZoneError> {
        self.0
            .in_tz(time_zone)
            .map(|zoned| zoned.to_string())
            .map_err(|_| TimeZoneError)
    }

    pub(crate) fn format_in_time_zone_with_pattern(
        self,
        time_zone: &str,
        pattern: &str,
    ) -> Result<String, TimeZoneError> {
        self.0
            .in_tz(time_zone)
            .map(|zoned| zoned.strftime(pattern).to_string())
            .map_err(|_| TimeZoneError)
    }

    pub(crate) fn calendar_key(self, time_zone: &str) -> Result<CalendarKey, TimeZoneError> {
        let zoned = self.0.in_tz(time_zone).map_err(|_| TimeZoneError)?;
        let date = zoned.date();
        let week = zoned.iso_week_date();
        Ok(CalendarKey {
            year: date.year(),
            month: date.month(),
            day: date.day(),
            iso_week_year: week.year(),
            iso_week: week.week(),
            hour: Some(zoned.hour()),
        })
    }
}

impl fmt::Display for UtcTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for UtcTimestamp {
    type Err = TimestampParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .parse::<Timestamp>()
            .map(Self)
            .map_err(|_| TimestampParseError)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("timestamp is outside the supported UTC range")]
pub struct TimestampError;

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("timestamp must be a valid timezone-qualified datetime")]
pub struct TimestampParseError;

/// Error returned when an IANA timezone cannot be resolved or applied.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("unknown or unavailable IANA timezone")]
pub struct TimeZoneError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_nanosecond_precision() {
        let timestamp = UtcTimestamp::from_unix_nanoseconds(1_735_689_600_123_456_789).unwrap();

        assert_eq!(timestamp.as_unix_nanoseconds(), 1_735_689_600_123_456_789);
        assert_eq!(timestamp.as_unix_milliseconds(), 1_735_689_600_123);
    }

    #[test]
    fn supports_negative_timestamps_before_epoch() {
        let timestamp = UtcTimestamp::from_unix_nanoseconds(-1).unwrap();

        assert_eq!(timestamp.as_unix_nanoseconds(), -1);
        assert_eq!(timestamp.as_unix_milliseconds(), 0);
    }

    #[test]
    fn rejects_values_outside_jiff_supported_range() {
        assert!(UtcTimestamp::from_unix_nanoseconds(i128::MAX).is_err());
        assert!(UtcTimestamp::from_unix_nanoseconds(i128::MIN).is_err());
    }

    #[test]
    fn orders_timestamps_by_exact_instant() {
        let first = UtcTimestamp::from_unix_nanoseconds(1).unwrap();
        let second = UtcTimestamp::from_unix_nanoseconds(2).unwrap();

        assert!(first < second);
    }

    #[test]
    fn parses_and_formats_timezone_qualified_instants() {
        let timestamp: UtcTimestamp = "2024-06-19T15:22:45-04:00".parse().unwrap();
        assert_eq!(timestamp.to_string(), "2024-06-19T19:22:45Z");
        assert!("2024-06-19T15:22:45".parse::<UtcTimestamp>().is_err());
    }

    #[test]
    fn applies_iana_daylight_saving_rules() {
        let timestamp = UtcTimestamp::from_unix_milliseconds(1_710_055_800_000).unwrap();

        assert_eq!(
            timestamp.format_in_time_zone("America/New_York").unwrap(),
            "2024-03-10T03:30:00-04:00[America/New_York]"
        );
    }

    #[test]
    fn rejects_unknown_timezones() {
        let timestamp = UtcTimestamp::from_unix_milliseconds(0).unwrap();

        assert!(timestamp.format_in_time_zone("Not/A_Real_Zone").is_err());
    }
}
