use super::super::{HorizontalEdgeConstraints, ViewportError};
use super::{HorizontalViewport, RightOffsetMode};

impl HorizontalViewport {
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

    pub(super) fn min_spacing_override(&self, plot_width: f64) -> Option<f64> {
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

    pub(super) fn correct_bar_spacing(&mut self) -> Result<(), ViewportError> {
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
}
