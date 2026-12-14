use thiserror::Error;

use crate::time::TimePoint;

/// Calendar/time granularity used to format a time-axis label.
///
/// This is intentionally separate from tick priority: a renderer may choose
/// to use the same label granularity for more than one tick weight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeLabelGranularity {
    Year,
    Month,
    Week,
    Day,
    Intraday,
    Minor,
}

impl TimeLabelGranularity {
    const fn pattern(self) -> &'static str {
        match self {
            Self::Year => "%Y",
            Self::Month => "%Y-%m",
            Self::Week => "%G-W%V",
            Self::Day => "%Y-%m-%d",
            Self::Intraday => "%H:%M",
            Self::Minor => "%H:%M:%S",
        }
    }
}

/// Deterministic time-axis label formatter backed by Jiff.
///
/// Absolute timestamps require an explicit IANA timezone. CalendarDate values
/// are formatted as civil dates and never acquire a timezone.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TimeAxisLabelFormatter {
    time_zone: Option<String>,
}

impl TimeAxisLabelFormatter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a formatter that interprets absolute timestamps in this IANA
    /// timezone. The name is validated when a timestamp is formatted.
    pub fn with_time_zone(mut self, time_zone: impl Into<String>) -> Self {
        self.time_zone = Some(time_zone.into());
        self
    }

    pub fn time_zone(&self) -> Option<&str> {
        self.time_zone.as_deref()
    }

    /// Formats a time point using a stable, numeric, 24-hour label pattern.
    ///
    /// Date-only values support year, month, ISO week, and day granularity.
    /// Intraday and minor labels require an absolute timestamp.
    pub fn format(
        &self,
        time: TimePoint,
        granularity: TimeLabelGranularity,
    ) -> Result<String, TimeAxisLabelError> {
        match time {
            TimePoint::CalendarDate(date) => {
                if matches!(
                    granularity,
                    TimeLabelGranularity::Intraday | TimeLabelGranularity::Minor
                ) {
                    return Err(TimeAxisLabelError::UnsupportedDateGranularity);
                }
                Ok(date.format_with_pattern(granularity.pattern()))
            }
            TimePoint::UtcTimestamp(timestamp) => {
                let time_zone = self
                    .time_zone
                    .as_deref()
                    .ok_or(TimeAxisLabelError::MissingTimeZone)?;
                timestamp
                    .format_in_time_zone_with_pattern(time_zone, granularity.pattern())
                    .map_err(|_| TimeAxisLabelError::InvalidTimeZone)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeAxisLabelError {
    #[error("formatting an absolute timestamp requires an explicit IANA timezone")]
    MissingTimeZone,
    #[error("the configured IANA timezone is unknown or unavailable")]
    InvalidTimeZone,
    #[error("date-only values cannot be formatted with an intraday granularity")]
    UnsupportedDateGranularity,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{CalendarDate, UtcTimestamp};

    fn date(value: &str) -> TimePoint {
        TimePoint::CalendarDate(value.parse::<CalendarDate>().unwrap())
    }

    fn timestamp(value: &str) -> TimePoint {
        TimePoint::UtcTimestamp(value.parse::<UtcTimestamp>().unwrap())
    }

    #[test]
    fn formats_civil_dates_by_calendar_granularity() {
        let formatter = TimeAxisLabelFormatter::new();
        let date = date("2024-02-29");

        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Year).unwrap(),
            "2024"
        );
        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Month).unwrap(),
            "2024-02"
        );
        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Week).unwrap(),
            "2024-W09"
        );
        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Day).unwrap(),
            "2024-02-29"
        );
    }

    #[test]
    fn formats_iso_week_year_across_gregorian_year_boundary() {
        let formatter = TimeAxisLabelFormatter::new();
        assert_eq!(
            formatter
                .format(date("2019-12-30"), TimeLabelGranularity::Week)
                .unwrap(),
            "2020-W01"
        );
    }

    #[test]
    fn formats_absolute_timestamps_in_the_configured_timezone() {
        let instant = timestamp("2024-06-19T23:30:00Z");
        let new_york = TimeAxisLabelFormatter::new().with_time_zone("America/New_York");
        let tokyo = TimeAxisLabelFormatter::new().with_time_zone("Asia/Tokyo");

        assert_eq!(
            new_york.format(instant, TimeLabelGranularity::Day).unwrap(),
            "2024-06-19"
        );
        assert_eq!(
            tokyo.format(instant, TimeLabelGranularity::Day).unwrap(),
            "2024-06-20"
        );
        assert_eq!(
            new_york
                .format(instant, TimeLabelGranularity::Intraday)
                .unwrap(),
            "19:30"
        );
        assert_eq!(
            new_york
                .format(instant, TimeLabelGranularity::Minor)
                .unwrap(),
            "19:30:00"
        );
    }

    #[test]
    fn requires_a_valid_timezone_for_absolute_timestamps() {
        let instant = timestamp("2024-06-19T23:30:00Z");
        assert_eq!(
            TimeAxisLabelFormatter::new().format(instant, TimeLabelGranularity::Day),
            Err(TimeAxisLabelError::MissingTimeZone)
        );
        assert_eq!(
            TimeAxisLabelFormatter::new()
                .with_time_zone("Not/A_Real_Zone")
                .format(instant, TimeLabelGranularity::Day),
            Err(TimeAxisLabelError::InvalidTimeZone)
        );
    }

    #[test]
    fn date_only_values_ignore_timezone_and_reject_intraday_labels() {
        let formatter = TimeAxisLabelFormatter::new().with_time_zone("Not/A_Real_Zone");
        let date = date("2024-06-19");

        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Day).unwrap(),
            "2024-06-19"
        );
        assert_eq!(
            formatter.format(date, TimeLabelGranularity::Intraday),
            Err(TimeAxisLabelError::UnsupportedDateGranularity)
        );
    }
}
