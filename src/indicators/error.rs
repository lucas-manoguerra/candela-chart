use crate::data::DataError;
use thiserror::Error;

/// Configuration, input-validation, or arithmetic failure in a built-in indicator.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum IndicatorError {
    /// A lookback or signal period must be greater than zero.
    #[error("indicator periods must be greater than zero")]
    InvalidPeriod,
    /// MACD requires its fast period to be smaller than its slow period.
    #[error("MACD fast period must be smaller than its slow period")]
    InvalidMacdPeriods,
    /// An intermediate arithmetic result exceeded the finite chart domain.
    #[error("indicator calculation produced a non-finite intermediate value")]
    NonFiniteCalculation,
    /// Input/output observation validation failed.
    #[error(transparent)]
    Data(#[from] DataError),
}
