use core::cmp::Ordering;

use super::{CalendarDate, UtcTimestamp};

/// Horizontal coordinate used by a time-based series.
///
/// Absolute timestamps and date-only values are separate domains. A date-only
/// value is never implicitly converted to midnight in a timezone.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimePoint {
    UtcTimestamp(UtcTimestamp),
    CalendarDate(CalendarDate),
}

impl TimePoint {
    pub const fn domain(self) -> TimeDomain {
        match self {
            Self::UtcTimestamp(_) => TimeDomain::UtcTimestamp,
            Self::CalendarDate(_) => TimeDomain::CalendarDate,
        }
    }

    pub(crate) fn cmp_same_domain(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::UtcTimestamp(left), Self::UtcTimestamp(right)) => Some(left.cmp(&right)),
            (Self::CalendarDate(left), Self::CalendarDate(right)) => Some(left.cmp(&right)),
            _ => None,
        }
    }
}

/// A series uses exactly one horizontal coordinate domain.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimeDomain {
    UtcTimestamp,
    CalendarDate,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_and_compares_time_domains() {
        let timestamp = UtcTimestamp::from_unix_milliseconds(1_735_689_600_000).unwrap();
        let date = CalendarDate::new(2025, 1, 1).unwrap();
        let timestamp_point = TimePoint::UtcTimestamp(timestamp);

        assert_eq!(timestamp_point.domain(), TimeDomain::UtcTimestamp);
        assert_eq!(
            TimePoint::CalendarDate(date).domain(),
            TimeDomain::CalendarDate
        );
        assert_eq!(
            timestamp_point.cmp_same_domain(TimePoint::UtcTimestamp(
                UtcTimestamp::from_unix_milliseconds(2).unwrap()
            )),
            Some(Ordering::Greater)
        );
        assert_eq!(
            timestamp_point.cmp_same_domain(TimePoint::CalendarDate(date)),
            None
        );
    }
}
