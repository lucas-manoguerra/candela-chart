use super::super::ViewportError;
use super::HorizontalViewport;

/// Immutable starting geometry retained by an active horizontal transition.
///
/// The snapshot is independent of pointer events and renderers. When an
/// append is compensated to keep the visible range stationary, its absolute
/// right offset must be shifted by the same logical-index delta as the live
/// viewport. Bar spacing remains the captured transition value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalViewportTransitionSnapshot {
    right_offset: f64,
    bar_spacing: f64,
}

impl HorizontalViewportTransitionSnapshot {
    /// Returns the captured right offset in bar-width units.
    pub const fn right_offset(self) -> f64 {
        self.right_offset
    }

    /// Returns the captured bar spacing in pixels.
    pub const fn bar_spacing(self) -> f64 {
        self.bar_spacing
    }

    pub(super) fn compensate_appended_indices(
        &mut self,
        appended_indices: f64,
    ) -> Result<(), ViewportError> {
        let right_offset = self.right_offset - appended_indices;
        if !appended_indices.is_finite() || !right_offset.is_finite() {
            return Err(ViewportError::NonFiniteRangeResult);
        }
        self.right_offset = right_offset;
        Ok(())
    }
}

impl HorizontalViewport {
    /// Captures the viewport geometry used as the starting point of a
    /// horizontal scroll or scale transition.
    pub const fn transition_snapshot(self) -> HorizontalViewportTransitionSnapshot {
        HorizontalViewportTransitionSnapshot {
            right_offset: self.right_offset(),
            bar_spacing: self.bar_spacing(),
        }
    }
}
