use crate::data::LogicalIndex;

use super::super::{HorizontalScaleTransform, ViewportError};
use super::HorizontalViewport;

/// Describes how the shared logical time domain changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HorizontalDataDomainChange {
    /// Points were added to the right without moving the first time point.
    PointsAddedToRight {
        new_base_index: LogicalIndex,
        replaced_whitespace: bool,
    },
    /// The first time point moved left, shifting existing logical indices.
    LeftEdgeShifted { new_base_index: LogicalIndex },
    /// The domain was replaced or rebuilt; no viewport compensation is applied.
    Reset { new_base_index: LogicalIndex },
}

impl HorizontalViewport {
    /// Enables or disables following newly added right-side points.
    pub fn set_shift_visible_range_on_new_bar(&mut self, enabled: bool) {
        self.shift_visible_range_on_new_bar = enabled;
    }

    /// Returns whether a visible latest bar causes the viewport to follow appends.
    pub const fn shift_visible_range_on_new_bar(self) -> bool {
        self.shift_visible_range_on_new_bar
    }

    /// Enables or disables following when an appended point replaces whitespace.
    pub fn set_allow_shift_visible_range_on_whitespace_replacement(&mut self, enabled: bool) {
        self.allow_shift_visible_range_on_whitespace_replacement = enabled;
    }

    /// Returns whether whitespace replacement may shift the visible range.
    pub const fn allow_shift_visible_range_on_whitespace_replacement(self) -> bool {
        self.allow_shift_visible_range_on_whitespace_replacement
    }

    /// Updates the shared logical domain and applies append compensation.
    ///
    /// Points added to the right follow the latest bar only when that bar was
    /// visible before the update and the configured options permit following.
    /// Otherwise the logical viewport is held in place by subtracting the
    /// appended index delta from the right offset.
    pub fn update_data_domain(
        &mut self,
        change: HorizontalDataDomainChange,
    ) -> Result<(), ViewportError> {
        let old_base_index = self.base_index();
        let (new_base_index, compensate, delta) = match change {
            HorizontalDataDomainChange::PointsAddedToRight {
                new_base_index,
                replaced_whitespace,
            } => {
                if new_base_index <= old_base_index {
                    return Err(ViewportError::InvalidDataDomainTransition);
                }

                let last_bar_visible = self.is_last_bar_visible()?;
                let should_follow = last_bar_visible
                    && self.shift_visible_range_on_new_bar
                    && (!replaced_whitespace
                        || self.allow_shift_visible_range_on_whitespace_replacement);
                let delta = (new_base_index.get() - old_base_index.get()) as f64;
                (new_base_index, !should_follow, delta)
            }
            HorizontalDataDomainChange::LeftEdgeShifted { new_base_index } => {
                if new_base_index <= old_base_index {
                    return Err(ViewportError::InvalidDataDomainTransition);
                }
                (new_base_index, false, 0.0)
            }
            HorizontalDataDomainChange::Reset { new_base_index } => (new_base_index, false, 0.0),
        };

        let mut candidate = *self;
        candidate.transform = HorizontalScaleTransform::new(
            candidate.plot_width(),
            candidate.bar_spacing(),
            candidate.right_offset(),
            new_base_index,
        )?;
        candidate.correct_bar_spacing()?;
        candidate.correct_right_offset()?;

        if compensate {
            let corrected_offset = candidate.right_offset() - delta;
            candidate.set_transform_with_corrected_offset(
                candidate.plot_width(),
                candidate.bar_spacing(),
                new_base_index,
                corrected_offset,
            )?;
        }

        candidate.visible_range()?;
        *self = candidate;
        Ok(())
    }
    fn is_last_bar_visible(self) -> Result<bool, ViewportError> {
        let visible = self.visible_range()?;
        let base_index = self.base_index().get() as f64;
        Ok(visible.from().get().floor() <= base_index && visible.to().get().ceil() >= base_index)
    }
}
