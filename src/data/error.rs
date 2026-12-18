use thiserror::Error;

/// Validation and update errors for time-series data.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DataError {
    #[error("chart values must be finite")]
    NonFiniteValue,
    #[error("volume values must not be negative")]
    NegativeVolume,
    #[error("OHLC high/low values are inconsistent")]
    InvalidOhlc,
    #[error("a series or shared chart domain cannot mix timestamp and calendar-date coordinates")]
    MixedTimeDomains,
    #[error("replacement data must have strictly increasing time points")]
    NonIncreasingTime,
    #[error("incremental update is older than the latest observation")]
    OutOfOrder,
    #[error("series observation time is not present in the shared time domain")]
    ObservationTimeNotInSharedDomain,
    #[error("cannot remove more observations than the series contains")]
    PopCountExceedsSeriesLength,
    #[error(
        "series index map append must extend the shared domain and series in strict tail order"
    )]
    InvalidSeriesIndexMapAppend,
}

#[cfg(test)]
mod tests {
    use super::DataError;

    #[test]
    fn exposes_stable_human_readable_validation_messages() {
        assert_eq!(
            DataError::NonFiniteValue.to_string(),
            "chart values must be finite"
        );
        assert_eq!(
            DataError::MixedTimeDomains.to_string(),
            "a series or shared chart domain cannot mix timestamp and calendar-date coordinates"
        );
    }
}
