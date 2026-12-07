use crate::data::LogicalIndex;

use super::{HorizontalScaleTransform, LogicalCoordinate, ScaleError, ScreenCoordinate};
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

/// Mutable horizontal viewport state backed by an immutable scale snapshot.
///
/// The state owns plot width, bar spacing, right offset, and the latest shared
/// logical index. Data bounds and interaction policies are intentionally
/// managed by higher-level viewport controllers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalViewport {
    transform: HorizontalScaleTransform,
}

impl HorizontalViewport {
    /// Creates a viewport and validates that more than one bar slot is visible.
    pub fn new(
        plot_width: f64,
        bar_spacing: f64,
        right_offset: f64,
        base_index: LogicalIndex,
    ) -> Result<Self, ViewportError> {
        let viewport = Self {
            transform: HorizontalScaleTransform::new(
                plot_width,
                bar_spacing,
                right_offset,
                base_index,
            )?,
        };
        viewport.visible_range()?;
        Ok(viewport)
    }

    /// Returns the continuous logical interval visible in the plot area.
    ///
    /// This follows the v5.3.0 time-scale model:
    /// to = base_index + right_offset,
    /// from = to - plot_width / bar_spacing + 1.
    pub fn visible_range(self) -> Result<VisibleLogicalRange, ViewportError> {
        let visible_bar_slots = self.plot_width() / self.bar_spacing();
        if !visible_bar_slots.is_finite() {
            return Err(ViewportError::NonFiniteRangeResult);
        }
        if visible_bar_slots <= 1.0 {
            return Err(ViewportError::InsufficientVisibleRange);
        }

        let to = self.base_index().get() as f64 + self.right_offset();
        let from = to - visible_bar_slots + 1.0;
        let from = LogicalCoordinate::new(from).map_err(|_| ViewportError::NonFiniteRangeResult)?;
        let to = LogicalCoordinate::new(to).map_err(|_| ViewportError::NonFiniteRangeResult)?;

        VisibleLogicalRange::new(from, to)
    }

    /// Replaces the visible interval while deriving spacing and right offset.
    ///
    /// The number of allocated bar slots is range.span() + 1, matching the
    /// upstream range-count convention.
    pub fn set_visible_range(&mut self, range: VisibleLogicalRange) -> Result<(), ViewportError> {
        let bar_slots = range.span() + 1.0;
        if !bar_slots.is_finite() {
            return Err(ViewportError::NonFiniteRangeResult);
        }

        let bar_spacing = self.plot_width() / bar_slots;
        let right_offset = range.to().get() - self.base_index().get() as f64;
        let candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                bar_spacing,
                right_offset,
                self.base_index(),
            )?,
        };
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Moves the viewport by a logical-coordinate delta without changing zoom.
    pub fn pan_by(&mut self, delta: f64) -> Result<(), ViewportError> {
        let shifted = self.visible_range()?.pan_by(delta)?;
        let right_offset = shifted.to().get() - self.base_index().get() as f64;
        let candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                self.bar_spacing(),
                right_offset,
                self.base_index(),
            )?,
        };
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Changes zoom while preserving the logical coordinate under a plot pixel.
    ///
    /// The factor multiplies bar spacing: values greater than 1 zoom in,
    /// while values in (0, 1) zoom out. The anchor is not clamped to the plot.
    pub fn zoom_about(
        &mut self,
        anchor: ScreenCoordinate,
        bar_spacing_factor: f64,
    ) -> Result<(), ViewportError> {
        if !bar_spacing_factor.is_finite() {
            return Err(ViewportError::NonFiniteZoomFactor);
        }
        if bar_spacing_factor <= 0.0 {
            return Err(ViewportError::NonPositiveZoomFactor);
        }

        let anchor_logical = self.transform.screen_to_logical(anchor)?;
        let new_bar_spacing = self.bar_spacing() * bar_spacing_factor;
        let anchor_delta = anchor.get() - (self.plot_width() - 1.0);
        let new_right_offset = anchor_logical.get()
            - self.base_index().get() as f64
            - 0.5
            - anchor_delta / new_bar_spacing;
        let candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                new_bar_spacing,
                new_right_offset,
                self.base_index(),
            )?,
        };
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Updates plot width, optionally preserving the visible logical range.
    ///
    /// When lock_visible_range is true, bar spacing scales proportionally
    /// with width. Otherwise spacing and right offset remain unchanged.
    pub fn resize(
        &mut self,
        new_plot_width: f64,
        lock_visible_range: bool,
    ) -> Result<(), ViewportError> {
        let new_bar_spacing = if lock_visible_range {
            self.bar_spacing() * new_plot_width / self.plot_width()
        } else {
            self.bar_spacing()
        };
        let candidate = Self {
            transform: HorizontalScaleTransform::new(
                new_plot_width,
                new_bar_spacing,
                self.right_offset(),
                self.base_index(),
            )?,
        };
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    pub const fn transform(self) -> HorizontalScaleTransform {
        self.transform
    }

    pub const fn plot_width(self) -> f64 {
        self.transform.plot_width()
    }

    pub const fn bar_spacing(self) -> f64 {
        self.transform.bar_spacing()
    }

    pub const fn right_offset(self) -> f64 {
        self.transform.right_offset()
    }

    pub const fn base_index(self) -> LogicalIndex {
        self.transform.base_index()
    }
}

/// Errors returned by continuous horizontal viewport operations.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ViewportError {
    #[error("visible logical range must have a finite positive span")]
    NonFiniteRangeSpan,
    #[error("visible logical range must be strictly increasing")]
    EmptyOrReversedRange,
    #[error("visible range must cover more than one bar slot")]
    InsufficientVisibleRange,
    #[error("pan delta must be finite")]
    NonFinitePanDelta,
    #[error("zoom range factor must be finite")]
    NonFiniteZoomFactor,
    #[error("zoom range factor must be greater than zero")]
    NonPositiveZoomFactor,
    #[error("viewport operation produced a non-finite or invalid range")]
    NonFiniteRangeResult,
    #[error(transparent)]
    Scale(#[from] ScaleError),
}
