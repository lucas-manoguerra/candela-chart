use crate::data::DataError;
use thiserror::Error;

/// Errors raised while building price-scale ranges and coordinate mappings.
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
    #[error("pixel margins must be non-negative")]
    InvalidPixelMargins,
    #[error("autoscale minMove must be finite and greater than zero")]
    InvalidMinMove,
    #[error("edge-mark padding must be finite and non-negative")]
    InvalidEdgeMarkPadding,
    #[error("price range endpoints must be finite")]
    NonFinitePrice,
    #[error("price range endpoints do not satisfy the required ordering")]
    InvalidPriceRange,
    #[error("price range span must be finite")]
    NonFiniteRangeSpan,
    #[error("price scale internal height must be greater than one pixel")]
    InsufficientInternalHeight,
    #[error("logarithmic price scales require a shared logarithmic formula")]
    MissingLogarithmicFormula,
    #[error("non-logarithmic price scales cannot accept a logarithmic formula")]
    UnexpectedLogarithmicFormula,
    #[error("series logarithmic formula does not match the shared price scale formula")]
    MismatchedLogarithmicFormula,
    #[error("percentage and indexed price transforms require a finite, non-zero base value")]
    InvalidBaseValue,
    #[error("series price transform mode does not match the shared price scale mode")]
    TransformModeMismatch,
    #[error("visible observation range is invalid or outside the series bounds")]
    InvalidObservationRange,
    #[error("series index map does not match the series observation count")]
    SeriesIndexMapMismatch,
    #[error("series index map does not match the shared time-domain length")]
    SeriesIndexMapDomainMismatch,
    #[error("visible logical range exceeds the precise index range")]
    VisibleLogicalRangeOutOfBounds,
    #[error(transparent)]
    ChartValue(#[from] DataError),
    #[error("price conversion produced a non-finite result")]
    NonFiniteResult,
    #[error("price coordinate must be finite")]
    NonFiniteCoordinate,
    #[error("price scale wheel delta must be finite")]
    NonFiniteWheelDelta,
}
