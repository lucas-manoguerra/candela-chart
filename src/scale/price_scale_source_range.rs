use super::{PriceRangeBounds, PriceScalePixelMargins};

/// Visible raw-price contribution from one series attached to a shared scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleSourceRange {
    bounds: PriceRangeBounds,
    base_value: Option<f64>,
    margins: PriceScalePixelMargins,
}

impl PriceScaleSourceRange {
    /// Creates one source contribution from its visible raw bounds and reference.
    pub const fn new(
        bounds: PriceRangeBounds,
        base_value: Option<f64>,
        margins: PriceScalePixelMargins,
    ) -> Self {
        Self {
            bounds,
            base_value,
            margins,
        }
    }

    /// Returns the visible raw-price bounds contributed by this source.
    pub const fn bounds(self) -> PriceRangeBounds {
        self.bounds
    }

    /// Returns this series' relative reference value, when required by the mode.
    pub const fn base_value(self) -> Option<f64> {
        self.base_value
    }

    /// Returns the pixel margins requested by this source.
    pub const fn margins(self) -> PriceScalePixelMargins {
        self.margins
    }
}
