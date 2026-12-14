mod calendar_date;
mod time_point;
mod utc_timestamp;

pub use calendar_date::{CalendarDate, CalendarDateError};
pub use time_point::{TimeDomain, TimePoint};
pub use utc_timestamp::{TimeZoneError, TimestampError, TimestampParseError, UtcTimestamp};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CalendarKey {
    pub(crate) year: i16,
    pub(crate) month: i8,
    pub(crate) day: i8,
    pub(crate) iso_week_year: i16,
    pub(crate) iso_week: i8,
    pub(crate) hour: Option<i8>,
}
