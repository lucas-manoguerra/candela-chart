use thiserror::Error;

use crate::{
    data::LogicalIndex,
    scale::{ScreenCoordinate, TimeTickCandidate, TimeTickMarkError, TimeTickWeight},
    time::{CalendarKey, TimeDomain, TimePoint},
};

const MAX_TIME_TICK_POINTS: usize = 100_000;

/// One point from the shared time domain, including its plot-local position.
///
/// Supply at least one point before the visible range when available. That
/// preceding point provides calendar context for classifying the first visible
/// point without emitting an off-screen candidate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeTickPoint {
    index: LogicalIndex,
    time: TimePoint,
    coordinate: ScreenCoordinate,
}

impl TimeTickPoint {
    pub fn new(
        index: LogicalIndex,
        time: TimePoint,
        coordinate: ScreenCoordinate,
    ) -> Result<Self, TimeTickCandidateGenerationError> {
        if index.get() < 0 {
            return Err(TimeTickCandidateGenerationError::NegativeLogicalIndex);
        }
        Ok(Self {
            index,
            time,
            coordinate,
        })
    }

    pub const fn index(self) -> LogicalIndex {
        self.index
    }

    pub const fn time(self) -> TimePoint {
        self.time
    }

    pub const fn coordinate(self) -> ScreenCoordinate {
        self.coordinate
    }
}

/// Renderer-neutral calendar boundary generator for the time-axis selector.
///
/// UTC instants are classified in the caller's explicit IANA timezone.
/// Date-only points remain civil dates and do not require or use a timezone.
#[derive(Debug, Default)]
pub struct TimeTickCandidateGenerator {
    candidates: Vec<TimeTickCandidate>,
    scratch: Vec<TimeTickCandidate>,
}

impl TimeTickCandidateGenerator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Generates calendar-aware candidates inside the inclusive visible pixel
    /// range. Input may include off-screen context points on either side.
    ///
    /// Timestamp domains require an explicit valid IANA timezone. Date-only
    /// domains ignore time_zone and are never converted to midnight UTC.
    /// Input indices and pixel coordinates must both be strictly increasing.
    pub fn rebuild(
        &mut self,
        points: &[TimeTickPoint],
        time_zone: Option<&str>,
        visible_from: ScreenCoordinate,
        visible_to: ScreenCoordinate,
    ) -> Result<&[TimeTickCandidate], TimeTickCandidateGenerationError> {
        if visible_from.get() > visible_to.get() {
            return Err(TimeTickCandidateGenerationError::InvalidVisibleRange);
        }
        if points.len() > MAX_TIME_TICK_POINTS {
            return Err(TimeTickCandidateGenerationError::TooManyPoints);
        }
        validate_points(points)?;

        let Some(first) = points.first() else {
            self.candidates.clear();
            return Ok(&self.candidates);
        };
        let domain = first.time.domain();
        if points.iter().any(|point| point.time.domain() != domain) {
            return Err(TimeTickCandidateGenerationError::MixedTimeDomains);
        }

        let mut keys = Vec::with_capacity(points.len());
        match domain {
            TimeDomain::CalendarDate => {
                for point in points {
                    let TimePoint::CalendarDate(date) = point.time else {
                        unreachable!("time domain was validated");
                    };
                    keys.push(date.calendar_key());
                }
            }
            TimeDomain::UtcTimestamp => {
                let time_zone =
                    time_zone.ok_or(TimeTickCandidateGenerationError::MissingTimeZone)?;
                for point in points {
                    let TimePoint::UtcTimestamp(timestamp) = point.time else {
                        unreachable!("time domain was validated");
                    };
                    keys.push(
                        timestamp
                            .calendar_key(time_zone)
                            .map_err(|_| TimeTickCandidateGenerationError::InvalidTimeZone)?,
                    );
                }
            }
        }

        self.scratch.clear();
        for index in 1..points.len() {
            let Some(weight) = classify_boundary(keys[index - 1], keys[index], domain) else {
                continue;
            };
            let point = points[index];
            if point.coordinate.get() < visible_from.get()
                || point.coordinate.get() > visible_to.get()
            {
                continue;
            }
            self.scratch.push(TimeTickCandidate::new(
                point.index,
                point.time,
                point.coordinate,
                weight,
            )?);
        }

        std::mem::swap(&mut self.candidates, &mut self.scratch);
        self.scratch.clear();
        Ok(&self.candidates)
    }

    pub fn candidates(&self) -> &[TimeTickCandidate] {
        &self.candidates
    }

    /// Clears published candidates while retaining allocated capacity.
    pub fn reset(&mut self) {
        self.candidates.clear();
        self.scratch.clear();
    }
}

fn validate_points(points: &[TimeTickPoint]) -> Result<(), TimeTickCandidateGenerationError> {
    for pair in points.windows(2) {
        if pair[0].index >= pair[1].index {
            return Err(TimeTickCandidateGenerationError::UnorderedLogicalIndices);
        }
        if pair[0].coordinate.get() >= pair[1].coordinate.get() {
            return Err(TimeTickCandidateGenerationError::UnorderedScreenCoordinates);
        }
    }
    Ok(())
}

fn classify_boundary(
    previous: CalendarKey,
    current: CalendarKey,
    domain: TimeDomain,
) -> Option<TimeTickWeight> {
    if previous.year != current.year {
        Some(TimeTickWeight::Year)
    } else if previous.month != current.month {
        Some(TimeTickWeight::Month)
    } else if previous.iso_week_year != current.iso_week_year
        || previous.iso_week != current.iso_week
    {
        Some(TimeTickWeight::Week)
    } else if previous.day != current.day {
        Some(TimeTickWeight::Day)
    } else if domain == TimeDomain::UtcTimestamp && previous.hour != current.hour {
        Some(TimeTickWeight::Intraday)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeTickCandidateGenerationError {
    #[error("time tick point logical indices must not be negative")]
    NegativeLogicalIndex,
    #[error("time tick points must have strictly increasing logical indices")]
    UnorderedLogicalIndices,
    #[error("time tick points must have strictly increasing screen coordinates")]
    UnorderedScreenCoordinates,
    #[error("time tick point count exceeds the supported limit")]
    TooManyPoints,
    #[error("visible time-axis coordinate range is invalid")]
    InvalidVisibleRange,
    #[error("a time series cannot mix calendar dates and UTC timestamps")]
    MixedTimeDomains,
    #[error("UTC timestamp tick generation requires an explicit IANA timezone")]
    MissingTimeZone,
    #[error("the configured IANA timezone is unknown or unavailable")]
    InvalidTimeZone,
    #[error(transparent)]
    Candidate(#[from] TimeTickMarkError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{CalendarDate, UtcTimestamp};

    fn pixel(value: f64) -> ScreenCoordinate {
        ScreenCoordinate::new(value).unwrap()
    }

    fn date_point(index: i64, date: &str, x: f64) -> TimeTickPoint {
        TimeTickPoint::new(
            LogicalIndex::new(index),
            TimePoint::CalendarDate(date.parse::<CalendarDate>().unwrap()),
            pixel(x),
        )
        .unwrap()
    }

    fn timestamp_point(index: i64, timestamp: &str, x: f64) -> TimeTickPoint {
        TimeTickPoint::new(
            LogicalIndex::new(index),
            TimePoint::UtcTimestamp(timestamp.parse::<UtcTimestamp>().unwrap()),
            pixel(x),
        )
        .unwrap()
    }

    #[test]
    fn classifies_year_month_week_and_day_boundaries() {
        let points = [
            date_point(0, "2023-12-31", 0.0),
            date_point(1, "2024-01-01", 10.0),
            date_point(2, "2024-02-01", 20.0),
            date_point(3, "2024-02-05", 30.0),
            date_point(4, "2024-02-06", 40.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, None, pixel(0.0), pixel(40.0))
            .unwrap();
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.weight())
                .collect::<Vec<_>>(),
            vec![
                TimeTickWeight::Year,
                TimeTickWeight::Month,
                TimeTickWeight::Week,
                TimeTickWeight::Day
            ]
        );
    }

    #[test]
    fn uses_iso_week_year_when_classifying_week_boundaries() {
        let points = [
            date_point(0, "2019-12-29", 0.0),
            date_point(1, "2019-12-30", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, None, pixel(0.0), pixel(10.0))
            .unwrap();
        assert_eq!(candidates[0].weight(), TimeTickWeight::Week);
    }

    #[test]
    fn emits_only_visible_candidates_but_uses_offscreen_context() {
        let points = [
            date_point(0, "2024-04-30", 0.0),
            date_point(1, "2024-05-01", 10.0),
            date_point(2, "2024-05-02", 20.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, None, pixel(10.0), pixel(10.0))
            .unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].index().get(), 1);
        assert_eq!(candidates[0].weight(), TimeTickWeight::Month);
    }

    #[test]
    fn classifies_intraday_points_in_the_explicit_timezone() {
        let points = [
            timestamp_point(0, "2024-06-19T13:00:00Z", 0.0),
            timestamp_point(1, "2024-06-19T14:00:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, Some("America/New_York"), pixel(0.0), pixel(10.0))
            .unwrap();
        assert_eq!(candidates[0].weight(), TimeTickWeight::Intraday);
    }

    #[test]
    fn does_not_emit_intraday_marks_within_the_same_local_hour() {
        let points = [
            timestamp_point(0, "2024-06-19T13:00:00Z", 0.0),
            timestamp_point(1, "2024-06-19T13:30:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, Some("America/New_York"), pixel(0.0), pixel(10.0))
            .unwrap();
        assert!(candidates.is_empty());
    }

    #[test]
    fn requires_and_validates_timezone_for_absolute_timestamps() {
        let points = [
            timestamp_point(0, "2024-06-19T13:00:00Z", 0.0),
            timestamp_point(1, "2024-06-19T14:00:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        assert_eq!(
            generator.rebuild(&points, None, pixel(0.0), pixel(10.0)),
            Err(TimeTickCandidateGenerationError::MissingTimeZone)
        );
        assert_eq!(
            generator.rebuild(&points, Some("Not/A_Real_Zone"), pixel(0.0), pixel(10.0)),
            Err(TimeTickCandidateGenerationError::InvalidTimeZone)
        );
    }

    #[test]
    fn handles_spring_dst_day_as_twenty_three_hours() {
        let before: UtcTimestamp = "2024-03-10T05:00:00Z".parse().unwrap();
        let after: UtcTimestamp = "2024-03-11T04:00:00Z".parse().unwrap();
        assert_eq!(
            after.as_unix_nanoseconds() - before.as_unix_nanoseconds(),
            23 * 60 * 60 * 1_000_000_000
        );
        let points = [
            timestamp_point(0, "2024-03-10T05:00:00Z", 0.0),
            timestamp_point(1, "2024-03-11T04:00:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, Some("America/New_York"), pixel(0.0), pixel(10.0))
            .unwrap();
        assert_eq!(candidates[0].weight(), TimeTickWeight::Week);
    }

    #[test]
    fn handles_fall_dst_day_as_twenty_five_hours() {
        let before: UtcTimestamp = "2024-11-03T04:00:00Z".parse().unwrap();
        let after: UtcTimestamp = "2024-11-04T05:00:00Z".parse().unwrap();
        assert_eq!(
            after.as_unix_nanoseconds() - before.as_unix_nanoseconds(),
            25 * 60 * 60 * 1_000_000_000
        );
        let points = [
            timestamp_point(0, "2024-11-03T04:00:00Z", 0.0),
            timestamp_point(1, "2024-11-04T05:00:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        let candidates = generator
            .rebuild(&points, Some("America/New_York"), pixel(0.0), pixel(10.0))
            .unwrap();
        assert_eq!(candidates[0].weight(), TimeTickWeight::Week);
    }

    #[test]
    fn rejects_mixed_domains_and_non_monotonic_inputs() {
        let mixed = [
            date_point(0, "2024-01-01", 0.0),
            timestamp_point(1, "2024-01-02T00:00:00Z", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        assert_eq!(
            generator.rebuild(&mixed, Some("UTC"), pixel(0.0), pixel(10.0)),
            Err(TimeTickCandidateGenerationError::MixedTimeDomains)
        );
        let unordered = [
            date_point(1, "2024-01-01", 0.0),
            date_point(0, "2024-01-02", 10.0),
        ];
        assert_eq!(
            generator.rebuild(&unordered, None, pixel(0.0), pixel(10.0)),
            Err(TimeTickCandidateGenerationError::UnorderedLogicalIndices)
        );
    }

    #[test]
    fn failed_rebuild_preserves_previous_candidates() {
        let points = [
            date_point(0, "2024-01-01", 0.0),
            date_point(1, "2024-01-02", 10.0),
        ];
        let mut generator = TimeTickCandidateGenerator::new();
        generator
            .rebuild(&points, None, pixel(0.0), pixel(10.0))
            .unwrap();
        let previous = generator.candidates().to_vec();
        assert_eq!(
            generator.rebuild(&points, None, pixel(20.0), pixel(10.0)),
            Err(TimeTickCandidateGenerationError::InvalidVisibleRange)
        );
        assert_eq!(generator.candidates(), previous);
    }
}
