use crate::{
    chart::{ChartDataChange, ChartDataChangeKind, ChartDataDomainChange},
    data::LogicalIndex,
};

use super::super::{HorizontalScaleTransform, ViewportError};
use super::{HorizontalViewport, HorizontalViewportTransitionSnapshot};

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
    /// A historical coordinate was inserted into the existing logical domain.
    /// When it is after the visible range, preserve existing visible indices by
    /// compensating the right offset. Otherwise preserve the right-side data anchor.
    HistoricalInsertion {
        insertion_index: LogicalIndex,
        new_base_index: LogicalIndex,
    },
    /// The domain was replaced or rebuilt; no viewport compensation is applied.
    /// Tail coordinates were removed while the remaining domain stayed non-empty.
    PointsRemovedFromRight { new_base_index: LogicalIndex },
    /// The domain was replaced or rebuilt; no viewport compensation is applied.
    Reset { new_base_index: LogicalIndex },
}

impl HorizontalDataDomainChange {
    /// Maps a committed chart mutation to the corresponding viewport transition.
    /// Returns `None` when the shared logical domain did not change or became empty.
    pub fn from_chart_data_change(change: &ChartDataChange) -> Option<Self> {
        let current_last = i64::try_from(change.current_domain_len().checked_sub(1)?).ok()?;
        let new_base_index = LogicalIndex::new(current_last);
        match change.domain_change() {
            ChartDataDomainChange::Unchanged => None,
            ChartDataDomainChange::ExtendedRight => Some(Self::PointsAddedToRight {
                new_base_index,
                replaced_whitespace: false,
            }),
            ChartDataDomainChange::HistoricalInsertion => Some(Self::HistoricalInsertion {
                insertion_index: change.domain_change_index()?,
                new_base_index,
            }),
            ChartDataDomainChange::Contracted
                if change.kind() == ChartDataChangeKind::Truncation =>
            {
                Some(Self::PointsRemovedFromRight { new_base_index })
            }
            ChartDataDomainChange::Contracted | ChartDataDomainChange::Replaced => {
                Some(Self::Reset { new_base_index })
            }
        }
    }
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
        self.update_data_domain_with_transition(change, &mut None)
    }

    /// Updates the shared domain and an optional active transition snapshot atomically.
    ///
    /// When a right-side append is compensated to keep the visible range in
    /// place, the same appended logical-index delta is subtracted from the
    /// captured transition right offset. This prevents the next scroll/scale
    /// update from restoring an absolute offset from before the append. The
    /// snapshot's captured bar spacing is unchanged. When the viewport follows
    /// the latest bar, or the domain is reset/shifted at the left edge, the
    /// transition snapshot is left unchanged.
    ///
    /// Both values are committed only after the candidate viewport and snapshot
    /// have been validated successfully.
    pub fn update_data_domain_with_transition(
        &mut self,
        change: HorizontalDataDomainChange,
        transition: &mut Option<HorizontalViewportTransitionSnapshot>,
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
                let delta =
                    ((new_base_index.get() as i128) - (old_base_index.get() as i128)) as f64;
                (new_base_index, !should_follow, delta)
            }
            HorizontalDataDomainChange::HistoricalInsertion {
                insertion_index,
                new_base_index,
            } => {
                if new_base_index <= old_base_index
                    || insertion_index.get() < 0
                    || insertion_index > new_base_index
                {
                    return Err(ViewportError::InvalidDataDomainTransition);
                }
                let visible = self.visible_range()?;
                let insertion_is_after_view = insertion_index.get() as f64 > visible.to().get();
                let delta =
                    ((new_base_index.get() as i128) - (old_base_index.get() as i128)) as f64;
                (new_base_index, insertion_is_after_view, delta)
            }
            HorizontalDataDomainChange::PointsRemovedFromRight { new_base_index } => {
                if new_base_index >= old_base_index || new_base_index.get() < 0 {
                    return Err(ViewportError::InvalidDataDomainTransition);
                }
                let visible = self.visible_range()?;
                let removal_is_after_view = visible.to().get() <= new_base_index.get() as f64;
                let delta =
                    ((new_base_index.get() as i128) - (old_base_index.get() as i128)) as f64;
                (new_base_index, removal_is_after_view, delta)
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
        let mut transition_candidate = *transition;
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
            if let Some(snapshot) = &mut transition_candidate {
                snapshot.compensate_appended_indices(delta)?;
            }
        }

        candidate.visible_range()?;
        *self = candidate;
        *transition = transition_candidate;
        Ok(())
    }

    fn is_last_bar_visible(self) -> Result<bool, ViewportError> {
        let visible = self.visible_range()?;
        let base_index = self.base_index().get() as f64;
        Ok(visible.from().get().floor() <= base_index && visible.to().get().ceil() >= base_index)
    }
}
