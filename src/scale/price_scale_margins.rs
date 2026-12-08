use super::PriceScaleError;

/// Proportional empty space reserved above and below the plotted price range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleMargins {
    top: f64,
    bottom: f64,
}

impl Default for PriceScaleMargins {
    fn default() -> Self {
        Self {
            top: 0.2,
            bottom: 0.1,
        }
    }
}

impl PriceScaleMargins {
    /// Creates margins whose sum leaves a non-empty plotting area.
    pub fn new(top: f64, bottom: f64) -> Result<Self, PriceScaleError> {
        if !top.is_finite() || !bottom.is_finite() {
            return Err(PriceScaleError::NonFiniteMargins);
        }
        if top < 0.0 || bottom < 0.0 || top + bottom >= 1.0 {
            return Err(PriceScaleError::InvalidMargins);
        }

        Ok(Self { top, bottom })
    }

    /// Returns the top margin as a fraction of the total height.
    pub const fn top(self) -> f64 {
        self.top
    }

    /// Returns the bottom margin as a fraction of the total height.
    pub const fn bottom(self) -> f64 {
        self.bottom
    }
}
