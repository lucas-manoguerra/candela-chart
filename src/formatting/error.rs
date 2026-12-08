use thiserror::Error;

/// Errors returned while configuring or applying numeric chart formatting.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceFormatError {
    #[error("minimum price movement must be finite and greater than zero")]
    InvalidMinMove,
    #[error("minimum price movement requires more than 16 decimal places")]
    UnsupportedMinMovePrecision,
    #[error("numeric precision must be between 0 and 16 decimal places")]
    InvalidPrecision,
    #[error("price precision cannot represent the configured minimum movement")]
    PrecisionBelowMinMove,
    #[error("price values must be finite")]
    NonFiniteValue,
    #[error("grouping size must be between 1 and 9 digits")]
    InvalidGroupingSize,
    #[error("decimal and grouping separators must be distinct")]
    AmbiguousSeparators,
    #[error("numeric separators cannot be digits or sign characters")]
    InvalidSeparator,
    #[error("rounding the price to its minimum movement overflowed")]
    RoundingOverflow,
}
