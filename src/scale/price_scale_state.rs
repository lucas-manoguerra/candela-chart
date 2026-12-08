use super::{
    PriceCoordinate, PriceScale, PriceScaleAutoRangeCoordinator,
    PriceScaleAutoRangeCoordinatorError, PriceScaleAutoRangeSource, PriceScaleAutoRangeUpdate,
    PriceScaleInteraction, PriceScaleMode, PriceScaleRange, TimeScale,
};

/// Owns the active manual range and coordinates it with automatic range updates.
///
/// One state instance represents one shared price scale. Automatic calculations
/// are retained independently from the manually selected range, so resetting
/// autoscale can immediately reuse the latest compatible automatic result.
#[derive(Debug)]
pub struct PriceScaleState {
    auto_range: PriceScaleAutoRangeCoordinator,
    interaction: PriceScaleInteraction,
    manual_range: Option<PriceScaleRange>,
    auto_scale: bool,
}

impl Default for PriceScaleState {
    fn default() -> Self {
        Self::new()
    }
}
impl PriceScaleState {
    /// Creates a state with autoscaling enabled and no calculated range.
    pub const fn new() -> Self {
        Self {
            auto_range: PriceScaleAutoRangeCoordinator::new(),
            interaction: PriceScaleInteraction::new(),
            manual_range: None,
            auto_scale: true,
        }
    }

    /// Recalculates the range only while autoscaling is enabled.
    ///
    /// Manual interaction deliberately skips source traversal and aggregation;
    /// the last automatic result remains available for a later reset.
    pub fn recalculate_auto_range(
        &mut self,
        time_scale: &TimeScale<'_>,
        sources: &[&dyn PriceScaleAutoRangeSource],
        mode: PriceScaleMode,
        min_move: f64,
        edge_mark_padding: f64,
    ) -> Result<Option<PriceScaleAutoRangeUpdate>, PriceScaleAutoRangeCoordinatorError> {
        if !self.auto_scale {
            return Ok(None);
        }

        self.auto_range
            .recalculate(time_scale, sources, mode, min_move, edge_mark_padding)
            .map(Some)
    }

    /// Returns the currently active range, preferring a manual override.
    pub fn range(&self) -> Option<PriceScaleRange> {
        self.manual_range
            .or_else(|| self.auto_range.current().map(|result| result.range()))
    }

    /// Returns whether automatic range updates are enabled.
    pub const fn is_auto_scale_enabled(&self) -> bool {
        self.auto_scale
    }

    /// Applies an explicit range and disables automatic range updates.
    pub fn set_manual_range(&mut self, range: PriceScaleRange) {
        self.interaction.cancel();
        self.auto_scale = false;
        self.manual_range = Some(range);
    }

    /// Re-enables autoscaling and removes the manual override.
    ///
    /// The next call to `recalculate_auto_range` selects a fresh range. If no
    /// visible sources contribute, the coordinator retains its last automatic
    /// range rather than the manually selected range.
    pub fn reset_auto_scale(&mut self) {
        self.interaction.cancel();
        self.manual_range = None;
        self.auto_scale = true;
    }

    /// Starts a scroll gesture and switches to manual mode when accepted.
    pub fn start_scroll(&mut self, scale: &PriceScale, coordinate: PriceCoordinate) -> bool {
        if self.range() != Some(scale.range()) || self.interaction.is_active() {
            return false;
        }
        if !self.interaction.start_scroll(scale, coordinate, false) {
            return false;
        }
        self.auto_scale = false;
        self.manual_range = Some(scale.range());
        true
    }

    /// Applies a scroll update to the active manual range.
    pub fn scroll_to(
        &mut self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
    ) -> Result<Option<PriceScaleRange>, super::PriceScaleError> {
        if self.manual_range != Some(scale.range()) {
            return Ok(None);
        }
        let Some(range) = self.interaction.scroll_to(scale, coordinate, false)? else {
            return Ok(None);
        };
        self.manual_range = Some(range);
        Ok(Some(range))
    }

    /// Ends the active scroll gesture.
    pub fn end_scroll(&mut self) -> bool {
        self.interaction.end_scroll()
    }

    /// Starts a scale gesture and switches to manual mode when accepted.
    pub fn start_scale(&mut self, scale: &PriceScale, coordinate: PriceCoordinate) -> bool {
        if self.range() != Some(scale.range()) || self.interaction.is_active() {
            return false;
        }
        if !self.interaction.start_scale(scale, coordinate) {
            return false;
        }
        self.auto_scale = false;
        self.manual_range = Some(scale.range());
        true
    }

    /// Applies a scale update to the active manual range.
    pub fn scale_to(
        &mut self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
    ) -> Result<Option<PriceScaleRange>, super::PriceScaleError> {
        if self.manual_range != Some(scale.range()) {
            return Ok(None);
        }
        let Some(range) = self.interaction.scale_to(scale, coordinate)? else {
            return Ok(None);
        };
        self.manual_range = Some(range);
        Ok(Some(range))
    }

    /// Applies anchored vertical wheel zoom and switches to manual mode on change.
    ///
    /// Stale scale geometry and concurrent pointer gestures are ignored. The
    /// caller applies the returned range and rebuilds `PriceScale` for rendering.
    pub fn zoom_by_wheel(
        &mut self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
        delta_y: f64,
    ) -> Result<Option<PriceScaleRange>, super::PriceScaleError> {
        if self.range() != Some(scale.range()) || self.interaction.is_active() {
            return Ok(None);
        }
        let Some(range) = self.interaction.zoom_by_wheel(scale, coordinate, delta_y)? else {
            return Ok(None);
        };
        self.auto_scale = false;
        self.manual_range = Some(range);
        Ok(Some(range))
    }
    /// Ends the active scale gesture.
    pub fn end_scale(&mut self) -> bool {
        self.interaction.end_scale()
    }

    /// Cancels an active gesture while preserving the current manual range.
    pub fn cancel_interaction(&mut self) -> bool {
        self.interaction.cancel()
    }

    /// Returns whether a pointer gesture currently owns the state.
    pub const fn is_interacting(&self) -> bool {
        self.interaction.is_active()
    }
}
