use super::super::{ScreenCoordinate, ViewportError};
use super::HorizontalViewport;

/// Controls whether zoom preserves the coordinate under the cursor.
impl HorizontalViewport {
    /// Enables or disables right-bar-stays-on-scroll zoom behavior.
    pub fn set_right_bar_stays_on_scroll(&mut self, enabled: bool) {
        self.right_bar_stays_on_scroll = enabled;
    }

    /// Returns whether zoom keeps the right bar's scroll position.
    pub const fn right_bar_stays_on_scroll(self) -> bool {
        self.right_bar_stays_on_scroll
    }

    /// Zooms around the supplied screen coordinate using the v5.3.0 scale convention.
    ///
    /// Positive scale zooms in; negative scale zooms out. Each scale unit changes
    /// bar spacing by one tenth of its current value. When right-bar-stays-on-scroll
    /// is disabled, the logical coordinate beneath the cursor is preserved.
    /// When enabled, the current right offset behavior is retained instead.
    pub fn zoom(&mut self, zoom_point: ScreenCoordinate, scale: f64) -> Result<(), ViewportError> {
        if !scale.is_finite() {
            return Err(ViewportError::NonFiniteZoomScale);
        }

        let current_spacing = self.bar_spacing();
        let requested_spacing = current_spacing + scale * (current_spacing / 10.0);
        let new_spacing = self.spacing_constraints.clamp(
            requested_spacing,
            self.plot_width(),
            self.min_spacing_override(self.plot_width()),
        )?;

        if self.right_bar_stays_on_scroll {
            self.set_bar_spacing(new_spacing)
        } else {
            self.zoom_about(zoom_point, new_spacing / current_spacing)
        }
    }
}
