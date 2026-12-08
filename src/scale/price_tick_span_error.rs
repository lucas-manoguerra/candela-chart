use thiserror::Error;

/// Errors returned while selecting a readable price-tick interval.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum PriceTickSpanError {
    #[error("logarithmic tick range span must be finite and greater than zero")]
    InvalidRangeSpan,
    #[error("minimum tick spacing must be finite and greater than zero")]
    InvalidMinimumSpacing,
    #[error("minimum price movement must be finite and greater than zero")]
    InvalidMinMove,
}
