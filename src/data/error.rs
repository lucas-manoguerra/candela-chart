use core::fmt;

/// Validation and update errors for time-series data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataError {
    NonFiniteValue,
    InvalidOhlc,
    MixedTimeDomains,
    NonIncreasingTime,
    OutOfOrder,
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteValue => "chart values must be finite",
            Self::InvalidOhlc => "OHLC high/low values are inconsistent",
            Self::MixedTimeDomains => {
                "a series or shared chart domain cannot mix timestamp and calendar-date coordinates"
            }
            Self::NonIncreasingTime => "replacement data must have strictly increasing time points",
            Self::OutOfOrder => "incremental update is older than the latest observation",
        };
        f.write_str(message)
    }
}

impl std::error::Error for DataError {}
