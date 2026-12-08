use thiserror::Error;

use super::{PriceScaleError, PriceTickSpanError};

/// Errors returned while generating linear price-axis tick marks.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum PriceTickMarkError {
    #[error("minimum tick spacing in pixels must be finite and greater than zero")]
    InvalidMinimumPixelSpacing,
    #[error("logarithmic tick marks require nonlinear interval selection")]
    UnsupportedLogarithmicMode,
    #[error("price-scale endpoint coordinates do not define a finite positive span")]
    InvalidCoordinateSpan,
    #[error("requested price-axis density exceeds the maximum supported tick count")]
    TooManyMarks,
    #[error("price tick indices exceed the exact integer precision of f64")]
    TickIndexPrecisionExhausted,
    #[error(transparent)]
    Span(#[from] PriceTickSpanError),
    #[error(transparent)]
    Scale(#[from] PriceScaleError),
}
