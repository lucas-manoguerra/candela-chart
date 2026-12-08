use thiserror::Error;

/// Errors raised while constructing or evaluating a price scale.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceScaleError {
    #[error("price scale height must be finite")]
    NonFiniteHeight,
    #[error("price scale height must be greater than zero")]
    NonPositiveHeight,
    #[error("price scale margins must be finite")]
    NonFiniteMargins,
    #[error("price scale margins must be non-negative and sum to less than one")]
    InvalidMargins,
    #[error("price range endpoints must be finite")]
    NonFinitePrice,
    #[error("price range must be strictly increasing")]
    InvalidPriceRange,
    #[error("price range span must be finite")]
    NonFiniteRangeSpan,
    #[error("price scale internal height must be greater than one pixel")]
    InsufficientInternalHeight,
    #[error("percentage and indexed price scales require a base value")]
    MissingBaseValue,
    #[error("percentage and indexed price scales require a non-zero base value")]
    InvalidBaseValue,
    #[error("price conversion produced a non-finite result")]
    NonFiniteResult,
    #[error("price coordinate must be finite")]
    NonFiniteCoordinate,
}
