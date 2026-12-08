use crate::data::LogicalIndex;

mod right_offset;
mod scroll_bounds;
mod zoom;

pub use right_offset::RightOffsetMode;
pub use scroll_bounds::HorizontalScrollBounds;

use super::{
    BarSpacingConstraints, HorizontalEdgeConstraints, HorizontalScaleTransform, LogicalCoordinate,
    ScaleError, ScreenCoordinate, ViewportError, VisibleLogicalRange,
};

const MIN_VISIBLE_BARS: f64 = 2.0;
/// Mutable horizontal viewport state backed by an immutable scale snapshot.
///
/// The state owns plot width, bar spacing, right offset, the latest shared
/// logical index, and fixed-edge policies. It derives data-bound scroll limits
/// without depending on a rendering backend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalViewport {
    transform: HorizontalScaleTransform,
    spacing_constraints: BarSpacingConstraints,
    edge_constraints: HorizontalEdgeConstraints,
    right_offset_mode: RightOffsetMode,
    right_bar_stays_on_scroll: bool,
}

impl HorizontalViewport {
    /// Creates a viewport using the default spacing limits.
    ///
    /// The default minimum spacing is 0.5 pixels; the default maximum is half
    /// the plot width. Fixed-edge constraints default to disabled.
    pub fn new(
        plot_width: f64,
        bar_spacing: f64,
        right_offset: f64,
        base_index: LogicalIndex,
    ) -> Result<Self, ViewportError> {
        Self::with_constraints(
            plot_width,
            bar_spacing,
            right_offset,
            base_index,
            BarSpacingConstraints::default(),
        )
    }

    /// Creates a viewport with explicit bar-spacing constraints.
    /// The initial right offset is corrected to the data-derived scroll bounds.
    pub fn with_constraints(
        plot_width: f64,
        bar_spacing: f64,
        right_offset: f64,
        base_index: LogicalIndex,
        spacing_constraints: BarSpacingConstraints,
    ) -> Result<Self, ViewportError> {
        let initial =
            HorizontalScaleTransform::new(plot_width, bar_spacing, right_offset, base_index)?;
        let bar_spacing =
            spacing_constraints.clamp(initial.bar_spacing(), initial.plot_width(), None)?;
        let mut viewport = Self {
            transform: HorizontalScaleTransform::new(
                initial.plot_width(),
                bar_spacing,
                initial.right_offset(),
                initial.base_index(),
            )?,
            spacing_constraints,
            edge_constraints: HorizontalEdgeConstraints::default(),
            right_offset_mode: RightOffsetMode::Bars(right_offset),
            right_bar_stays_on_scroll: false,
        };
        viewport.correct_right_offset()?;
        viewport.visible_range()?;
        Ok(viewport)
    }

    /// Updates fixed-edge policies and corrects spacing and offset atomically.
    pub fn set_edge_constraints(
        &mut self,
        edge_constraints: HorizontalEdgeConstraints,
    ) -> Result<(), ViewportError> {
        let mut candidate = *self;
        candidate.edge_constraints = edge_constraints;
        candidate.correct_bar_spacing()?;
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Returns the active fixed-edge policies.
    pub const fn edge_constraints(self) -> HorizontalEdgeConstraints {
        self.edge_constraints
    }

    fn min_spacing_override(&self, plot_width: f64) -> Option<f64> {
        if self.edge_constraints.fix_left_edge() && self.edge_constraints.fix_right_edge() {
            let point_count = self.base_index().get() as f64 + 1.0;
            let minimum = if point_count == 1.0 {
                plot_width * 0.5
            } else {
                plot_width / point_count
            };
            Some(minimum)
        } else {
            None
        }
    }

    fn correct_bar_spacing(&mut self) -> Result<(), ViewportError> {
        let old_spacing = self.bar_spacing();
        let corrected = self.spacing_constraints.clamp(
            old_spacing,
            self.plot_width(),
            self.min_spacing_override(self.plot_width()),
        )?;
        if corrected != old_spacing {
            let right_offset = match self.right_offset_mode {
                RightOffsetMode::Bars(_) => self.right_offset(),
                RightOffsetMode::Pixels(_) => self.right_offset() * old_spacing / corrected,
            };
            self.set_transform_with_corrected_offset(
                self.plot_width(),
                corrected,
                self.base_index(),
                right_offset,
            )?;
        }
        Ok(())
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
    /// The right offset is corrected to the active data-derived and fixed-edge bounds.
    ///
    /// The number of allocated bar slots is range.span() + 1, matching the
    /// upstream range-count convention. Spacing limits may adjust the result.
    pub fn set_visible_range(&mut self, range: VisibleLogicalRange) -> Result<(), ViewportError> {
        let bar_slots = range.span() + 1.0;
        if !bar_slots.is_finite() {
            return Err(ViewportError::NonFiniteRangeResult);
        }

        let requested_spacing = self.plot_width() / bar_slots;
        let bar_spacing = self.spacing_constraints.clamp(
            requested_spacing,
            self.plot_width(),
            self.min_spacing_override(self.plot_width()),
        )?;
        let right_offset = range.to().get() - self.base_index().get() as f64;
        let mut candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                bar_spacing,
                right_offset,
                self.base_index(),
            )?,
            spacing_constraints: self.spacing_constraints,
            edge_constraints: self.edge_constraints,
            right_offset_mode: self.right_offset_mode,
            right_bar_stays_on_scroll: self.right_bar_stays_on_scroll,
        };
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Returns the right-offset limits for the current data count and scale.
    ///
    /// The default policy keeps up to two data bars visible while allowing
    /// empty space on either side. Fixed-edge policies replace the respective
    /// bound; fewer bars are required when data or visible slots are limited.
    pub fn scroll_bounds(self) -> Result<HorizontalScrollBounds, ViewportError> {
        let visible_bar_slots = self.plot_width() / self.bar_spacing();
        if !visible_bar_slots.is_finite() {
            return Err(ViewportError::NonFiniteRangeResult);
        }

        let base_index = self.base_index().get() as f64;
        let point_count = base_index + 1.0;
        let min_visible_bars = MIN_VISIBLE_BARS.min(point_count).min(visible_bar_slots);
        let bars_estimation = if self.edge_constraints.fix_left_edge() {
            visible_bar_slots
        } else {
            min_visible_bars
        };
        let raw_min = -base_index - 1.0 + bars_estimation;
        let raw_max = if self.edge_constraints.fix_right_edge() {
            0.0
        } else {
            visible_bar_slots - min_visible_bars
        };
        if !raw_min.is_finite() || !raw_max.is_finite() {
            return Err(ViewportError::InvalidScrollBounds);
        }

        // The upstream correction applies the minimum first and maximum second.
        // When fixed-edge policies conflict, the maximum therefore takes precedence.
        let (min_right_offset, max_right_offset) = if raw_min > raw_max {
            (raw_max, raw_max)
        } else {
            (raw_min, raw_max)
        };

        Ok(HorizontalScrollBounds {
            min_right_offset,
            max_right_offset,
        })
    }
    fn correct_right_offset(&mut self) -> Result<(), ViewportError> {
        self.set_transform_with_corrected_offset(
            self.plot_width(),
            self.bar_spacing(),
            self.base_index(),
            self.right_offset(),
        )
    }
    /// Fits the requested data interval and optional right margin into the plot.
    ///
    /// Shared logical indices are zero-based, so the first data index is zero.
    /// A single-point interval is expanded to two bar slots before spacing
    /// limits are applied. The viewport base index becomes last_index.
    /// The returned range includes spacing and scroll-bound corrections.
    pub fn fit_content(
        &mut self,
        last_index: LogicalIndex,
        right_offset_bars: f64,
    ) -> Result<VisibleLogicalRange, ViewportError> {
        if let RightOffsetMode::Pixels(pixels) = self.right_offset_mode {
            return self.fit_content_with_pixel_offset(last_index, pixels);
        }
        if !right_offset_bars.is_finite() {
            return Err(ViewportError::Scale(ScaleError::NonFiniteRightOffset));
        }

        let base_transform =
            HorizontalScaleTransform::new(self.plot_width(), self.bar_spacing(), 0.0, last_index)?;
        let to = LogicalCoordinate::new(last_index.get() as f64 + right_offset_bars)
            .map_err(|_| ViewportError::NonFiniteRangeResult)?;
        let from = LogicalCoordinate::new(if to.get() == 0.0 { -1.0 } else { 0.0 })
            .map_err(|_| ViewportError::NonFiniteRangeResult)?;
        let requested_range = VisibleLogicalRange::new(from, to)?;
        let mut candidate = Self {
            transform: base_transform,
            spacing_constraints: self.spacing_constraints,
            edge_constraints: self.edge_constraints,
            right_offset_mode: RightOffsetMode::Bars(right_offset_bars),
            right_bar_stays_on_scroll: self.right_bar_stays_on_scroll,
        };
        candidate.set_visible_range(requested_range)?;
        let visible = candidate.visible_range()?;
        *self = candidate;
        Ok(visible)
    }

    /// Moves the viewport by a logical-coordinate delta without changing zoom.
    /// The resulting offset is clamped to the current data-derived scroll bounds.
    pub fn pan_by(&mut self, delta: f64) -> Result<(), ViewportError> {
        let shifted = self.visible_range()?.pan_by(delta)?;
        let right_offset = shifted.to().get() - self.base_index().get() as f64;
        let mut candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                self.bar_spacing(),
                right_offset,
                self.base_index(),
            )?,
            spacing_constraints: self.spacing_constraints,
            edge_constraints: self.edge_constraints,
            right_offset_mode: self.right_offset_mode,
            right_bar_stays_on_scroll: self.right_bar_stays_on_scroll,
        };
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Changes zoom while preserving the logical coordinate under a plot pixel.
    ///
    /// The factor multiplies bar spacing: values greater than 1 zoom in,
    /// while values in (0, 1) zoom out. The anchor is not clamped to the plot.
    /// Data-derived and fixed-edge bounds may still correct the resulting offset.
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
        let requested_spacing = self.bar_spacing() * bar_spacing_factor;
        let new_bar_spacing = self.spacing_constraints.clamp(
            requested_spacing,
            self.plot_width(),
            self.min_spacing_override(self.plot_width()),
        )?;
        let anchor_delta = anchor.get() - (self.plot_width() - 1.0);
        let new_right_offset = anchor_logical.get()
            - self.base_index().get() as f64
            - 0.5
            - anchor_delta / new_bar_spacing;
        let mut candidate = Self {
            transform: HorizontalScaleTransform::new(
                self.plot_width(),
                new_bar_spacing,
                new_right_offset,
                self.base_index(),
            )?,
            spacing_constraints: self.spacing_constraints,
            edge_constraints: self.edge_constraints,
            right_offset_mode: self.right_offset_mode,
            right_bar_stays_on_scroll: self.right_bar_stays_on_scroll,
        };
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Updates plot width, optionally preserving the visible logical range.
    ///
    /// When lock_visible_range is true, requested spacing scales proportionally
    /// with width. Spacing constraints and scroll bounds may adjust the result.
    /// Without the lock, spacing is retained subject to width constraints and
    /// the right offset is corrected to the active data-derived and fixed-edge bounds.
    pub fn resize(
        &mut self,
        new_plot_width: f64,
        lock_visible_range: bool,
    ) -> Result<(), ViewportError> {
        let provisional = HorizontalScaleTransform::new(
            new_plot_width,
            self.bar_spacing(),
            self.right_offset(),
            self.base_index(),
        )?;
        let requested_spacing = if lock_visible_range {
            self.bar_spacing() * new_plot_width / self.plot_width()
        } else {
            self.bar_spacing()
        };
        let new_bar_spacing = self.spacing_constraints.clamp(
            requested_spacing,
            provisional.plot_width(),
            self.min_spacing_override(provisional.plot_width()),
        )?;
        let mut candidate = Self {
            transform: HorizontalScaleTransform::new(
                provisional.plot_width(),
                new_bar_spacing,
                provisional.right_offset(),
                provisional.base_index(),
            )?,
            spacing_constraints: self.spacing_constraints,
            edge_constraints: self.edge_constraints,
            right_offset_mode: self.right_offset_mode,
            right_bar_stays_on_scroll: self.right_bar_stays_on_scroll,
        };
        candidate.correct_right_offset()?;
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

    /// Returns the spacing limits used by this viewport.
    pub const fn spacing_constraints(self) -> BarSpacingConstraints {
        self.spacing_constraints
    }
}
