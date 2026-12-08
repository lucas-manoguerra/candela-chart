/// Inclusive effective limits for the viewport right offset, measured in bar widths.
///
/// Contradictory fixed-edge bounds collapse to the upper limit, matching upstream correction order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScrollBounds {
    pub(super) min_right_offset: f64,
    pub(super) max_right_offset: f64,
}

impl HorizontalScrollBounds {
    /// Returns the minimum permitted right offset.
    pub const fn min_right_offset(self) -> f64 {
        self.min_right_offset
    }

    /// Returns the maximum permitted right offset.
    pub const fn max_right_offset(self) -> f64 {
        self.max_right_offset
    }
}

use super::super::ViewportError;
use super::HorizontalViewport;

impl HorizontalViewport {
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
        let min_visible_bars = super::MIN_VISIBLE_BARS
            .min(point_count)
            .min(visible_bar_slots);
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

    pub(super) fn correct_right_offset(&mut self) -> Result<(), ViewportError> {
        self.set_transform_with_corrected_offset(
            self.plot_width(),
            self.bar_spacing(),
            self.base_index(),
            self.right_offset(),
        )
    }
}
