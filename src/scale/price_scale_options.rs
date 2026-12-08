use super::{PriceScaleMargins, PriceScaleMode};

/// Immutable configuration for a price-scale mapping.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceScaleOptions {
    mode: PriceScaleMode,
    margins: PriceScaleMargins,
    inverted: bool,
    base_value: Option<f64>,
}

impl PriceScaleOptions {
    /// Creates options for the selected mode with standard scale margins.
    pub fn new(mode: PriceScaleMode) -> Self {
        Self {
            mode,
            margins: PriceScaleMargins::default(),
            inverted: false,
            base_value: None,
        }
    }

    /// Sets proportional top and bottom margins.
    pub const fn with_margins(mut self, margins: PriceScaleMargins) -> Self {
        self.margins = margins;
        self
    }

    /// Reverses the vertical direction of the scale.
    pub const fn with_inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    /// Sets the reference value required by percentage and indexed modes.
    pub fn with_base_value(mut self, base_value: f64) -> Self {
        self.base_value = Some(base_value);
        self
    }

    /// Returns the selected price transformation mode.
    pub const fn mode(self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the proportional top and bottom margins.
    pub const fn margins(self) -> PriceScaleMargins {
        self.margins
    }

    /// Returns whether the vertical direction is inverted.
    pub const fn is_inverted(self) -> bool {
        self.inverted
    }

    /// Returns the optional reference value for relative modes.
    pub const fn base_value(self) -> Option<f64> {
        self.base_value
    }
}
