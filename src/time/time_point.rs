use core::cmp::Ordering;

use super::CalendarDate;

/// Horizontal coordinate used by a time-based series.
///
/// Timestamps are signed Unix milliseconds in UTC. Calendar dates preserve
/// date-only semantics and are not converted to midnight in an implicit zone.
/// Values from different domains have no meaningful ordering.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimePoint {
    UtcTimestampMillis(i64),
    CalendarDate(CalendarDate),
}

impl TimePoint {
    pub const fn domain(self) -> TimeDomain {
        match self {
            Self::UtcTimestampMillis(_) => TimeDomain::UtcTimestampMillis,
            Self::CalendarDate(_) => TimeDomain::CalendarDate,
        }
    }

    pub(crate) fn cmp_same_domain(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::UtcTimestampMillis(left), Self::UtcTimestampMillis(right)) => {
                Some(left.cmp(&right))
            }
            (Self::CalendarDate(left), Self::CalendarDate(right)) => Some(left.cmp(&right)),
            _ => None,
        }
    }
}

/// A series uses exactly one horizontal coordinate domain.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimeDomain {
    UtcTimestampMillis,
    CalendarDate,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_time_domain() {
        let timestamp = TimePoint::UtcTimestampMillis(1_735_689_600_000);
        let date = CalendarDate::new(2025, 1, 1).unwrap();

        assert_eq!(timestamp.domain(), TimeDomain::UtcTimestampMillis);
        assert_eq!(
            TimePoint::CalendarDate(date).domain(),
            TimeDomain::CalendarDate
        );
        assert_eq!(
            timestamp.cmp_same_domain(TimePoint::UtcTimestampMillis(2)),
            Some(Ordering::Greater)
        );
        assert_eq!(
            timestamp.cmp_same_domain(TimePoint::CalendarDate(date)),
            None
        );
    }
}
