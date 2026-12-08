use thiserror::Error;

use super::{PriceScaleError, PriceTickSpanError};

/// Errors returned while generating price-axis tick marks.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum PriceTickMarkError {
    #[error("edge-mark padding must be finite and greater than zero")]
    InvalidEdgeMarkPadding,
    #[error("edge-mark padding must leave room for both boundary labels")]
    EdgeMarkPaddingExceedsScaleHeight,
    #[error("minimum tick spacing in pixels must be finite and greater than zero")]
    InvalidMinimumPixelSpacing,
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
