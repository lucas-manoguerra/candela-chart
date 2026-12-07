use super::LogicalCoordinate;
use thiserror::Error;

/// A finite, non-empty interval on the continuous logical time axis.
///
/// The range is independent of loaded data bounds. Fractional endpoints
/// represent partially visible bar slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibleLogicalRange {
    from: LogicalCoordinate,
    to: LogicalCoordinate,
}

impl VisibleLogicalRange {
    /// Creates a range whose end is strictly greater than its start.
    pub fn new(from: LogicalCoordinate, to: LogicalCoordinate) -> Result<Self, ViewportError> {
        let span = to.get() - from.get();
        if !span.is_finite() {
            return Err(ViewportError::NonFiniteRangeSpan);
        }
        if span <= 0.0 {
            return Err(ViewportError::EmptyOrReversedRange);
        }

        Ok(Self { from, to })
    }

    /// Shifts both endpoints by a logical-coordinate delta.
    ///
    /// Positive values move the visible window toward newer logical indices.
    pub fn pan_by(self, delta: f64) -> Result<Self, ViewportError> {
        if !delta.is_finite() {
            return Err(ViewportError::NonFinitePanDelta);
        }

        let from = LogicalCoordinate::new(self.from.get() + delta)
            .map_err(|_| ViewportError::NonFiniteRangeResult)?;
        let to = LogicalCoordinate::new(self.to.get() + delta)
            .map_err(|_| ViewportError::NonFiniteRangeResult)?;

        Self::new(from, to).map_err(|_| ViewportError::NonFiniteRangeResult)
    }

    /// Scales the range around a fixed logical anchor.
    ///
    /// A factor greater than one zooms out; a factor between zero and one
    /// zooms in. The anchor remains at the same relative position in the view.
    pub fn zoom_about(
        self,
        anchor: LogicalCoordinate,
        range_factor: f64,
    ) -> Result<Self, ViewportError> {
        if !range_factor.is_finite() {
            return Err(ViewportError::NonFiniteZoomFactor);
        }
        if range_factor <= 0.0 {
            return Err(ViewportError::NonPositiveZoomFactor);
        }

        let from = anchor.get() + (self.from.get() - anchor.get()) * range_factor;
        let to = anchor.get() + (self.to.get() - anchor.get()) * range_factor;
        let from = LogicalCoordinate::new(from).map_err(|_| ViewportError::NonFiniteRangeResult)?;
        let to = LogicalCoordinate::new(to).map_err(|_| ViewportError::NonFiniteRangeResult)?;

        Self::new(from, to).map_err(|_| ViewportError::NonFiniteRangeResult)
    }

    pub const fn from(self) -> LogicalCoordinate {
        self.from
    }

    pub const fn to(self) -> LogicalCoordinate {
        self.to
    }

    pub fn span(self) -> f64 {
        self.to.get() - self.from.get()
    }
}

/// Errors returned by continuous horizontal viewport operations.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ViewportError {
    #[error("visible logical range must have a finite positive span")]
    NonFiniteRangeSpan,
    #[error("visible logical range must be strictly increasing")]
    EmptyOrReversedRange,
    #[error("pan delta must be finite")]
    NonFinitePanDelta,
    #[error("zoom range factor must be finite")]
    NonFiniteZoomFactor,
    #[error("zoom range factor must be greater than zero")]
    NonPositiveZoomFactor,
    #[error("viewport operation produced a non-finite or invalid range")]
    NonFiniteRangeResult,
}
