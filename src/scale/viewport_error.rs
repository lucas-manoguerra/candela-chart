use super::ScaleError;
use thiserror::Error;

/// Errors returned by continuous horizontal viewport operations.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ViewportError {
    #[error("visible logical range must have a finite positive span")]
    NonFiniteRangeSpan,
    #[error("visible logical range must be strictly increasing")]
    EmptyOrReversedRange,
    #[error("visible range must cover more than one bar slot")]
    InsufficientVisibleRange,
    #[error("computed horizontal scroll bounds are invalid")]
    InvalidScrollBounds,
    #[error("bar-spacing limits must be finite")]
    NonFiniteBarSpacingLimit,
    #[error("bar-spacing limits must be greater than zero")]
    NonPositiveBarSpacingLimit,
    #[error("maximum bar spacing must be greater than or equal to minimum bar spacing")]
    InvalidBarSpacingLimits,
    #[error("plot width is too small for the configured minimum bar spacing")]
    IncompatibleBarSpacingLimits,
    #[error("data-domain change must advance the logical base index for append or left-edge shift")]
    InvalidDataDomainTransition,
    #[error("pixel right offset must be finite")]
    NonFiniteRightOffsetPixels,
    #[error("pan delta must be finite")]
    NonFinitePanDelta,
    #[error("zoom scale must be finite")]
    NonFiniteZoomScale,
    #[error("zoom range factor must be finite")]
    NonFiniteZoomFactor,
    #[error("zoom range factor must be greater than zero")]
    NonPositiveZoomFactor,
    #[error("viewport operation produced a non-finite or invalid range")]
    NonFiniteRangeResult,
    #[error(transparent)]
    Scale(#[from] ScaleError),
}
