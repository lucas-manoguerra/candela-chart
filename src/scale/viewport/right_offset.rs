use crate::data::LogicalIndex;

use super::super::{HorizontalScaleTransform, ScaleError, ViewportError, VisibleLogicalRange};
use super::HorizontalViewport;

/// Configuration for the viewport's right margin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RightOffsetMode {
    /// Keep the margin measured in bar widths.
    Bars(f64),
    /// Use a fixed pixel margin when fitting content and preserve the current
    /// pixel distance when bar spacing changes.
    Pixels(f64),
}

impl HorizontalViewport {
    pub(super) fn set_transform_with_corrected_offset(
        &mut self,
        plot_width: f64,
        bar_spacing: f64,
        base_index: LogicalIndex,
        requested_offset: f64,
    ) -> Result<(), ViewportError> {
        if requested_offset.is_nan() {
            return Err(ViewportError::NonFiniteRangeResult);
        }

        self.transform = HorizontalScaleTransform::new(plot_width, bar_spacing, 0.0, base_index)?;
        let bounds = self.scroll_bounds()?;
        let corrected =
            requested_offset.clamp(bounds.min_right_offset(), bounds.max_right_offset());
        self.transform =
            HorizontalScaleTransform::new(plot_width, bar_spacing, corrected, base_index)?;
        Ok(())
    }
    /// Sets the right margin in bar widths and switches to bar-based mode.
    pub fn set_right_offset_bars(&mut self, right_offset: f64) -> Result<(), ViewportError> {
        if !right_offset.is_finite() {
            return Err(ViewportError::Scale(ScaleError::NonFiniteRightOffset));
        }

        let mut candidate = *self;
        candidate.right_offset_mode = RightOffsetMode::Bars(right_offset);
        candidate.set_transform_with_corrected_offset(
            candidate.plot_width(),
            candidate.bar_spacing(),
            candidate.base_index(),
            right_offset,
        )?;
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Sets a finite right margin in pixels and switches to pixel-based mode.
    pub fn set_right_offset_pixels(&mut self, pixels: f64) -> Result<(), ViewportError> {
        if !pixels.is_finite() {
            return Err(ViewportError::NonFiniteRightOffsetPixels);
        }

        let mut candidate = *self;
        candidate.right_offset_mode = RightOffsetMode::Pixels(pixels);
        let right_offset = pixels / candidate.bar_spacing();
        candidate.set_transform_with_corrected_offset(
            candidate.plot_width(),
            candidate.bar_spacing(),
            candidate.base_index(),
            right_offset,
        )?;
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    /// Returns the configured right-offset mode.
    pub const fn right_offset_mode(self) -> RightOffsetMode {
        self.right_offset_mode
    }

    /// Changes bar spacing, preserving the current pixel margin in pixel mode
    /// or the bar margin in bar-based mode.
    pub fn set_bar_spacing(&mut self, requested: f64) -> Result<(), ViewportError> {
        let mut candidate = *self;
        let spacing = candidate.spacing_constraints.clamp(
            requested,
            candidate.plot_width(),
            candidate.min_spacing_override(candidate.plot_width()),
        )?;
        let right_offset = match candidate.right_offset_mode {
            RightOffsetMode::Bars(_) => candidate.right_offset(),
            RightOffsetMode::Pixels(_) => {
                candidate.right_offset() * candidate.bar_spacing() / spacing
            }
        };
        candidate.set_transform_with_corrected_offset(
            candidate.plot_width(),
            spacing,
            candidate.base_index(),
            right_offset,
        )?;
        candidate.correct_right_offset()?;
        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }

    pub(super) fn fit_content_with_pixel_offset(
        &mut self,
        last_index: LogicalIndex,
        pixels: f64,
    ) -> Result<VisibleLogicalRange, ViewportError> {
        let mut candidate = *self;
        candidate.transform = HorizontalScaleTransform::new(
            candidate.plot_width(),
            candidate.bar_spacing(),
            0.0,
            last_index,
        )?;

        let point_count = last_index.get() as f64 + 1.0;
        let requested_spacing = (candidate.plot_width() - pixels) / point_count;
        let spacing = candidate.spacing_constraints.clamp(
            requested_spacing,
            candidate.plot_width(),
            candidate.min_spacing_override(candidate.plot_width()),
        )?;
        let right_offset = pixels / spacing;

        candidate.set_transform_with_corrected_offset(
            candidate.plot_width(),
            spacing,
            last_index,
            right_offset,
        )?;
        candidate.right_offset_mode = RightOffsetMode::Pixels(pixels);
        candidate.correct_right_offset()?;
        let visible = candidate.visible_range()?;
        *self = candidate;
        Ok(visible)
    }
}
