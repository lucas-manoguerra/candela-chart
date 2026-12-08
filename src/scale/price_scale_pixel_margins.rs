use super::PriceScaleError;

/// Additional pixel padding contributed by visible series and edge marks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceScalePixelMargins {
    above: f64,
    below: f64,
}

impl PriceScalePixelMargins {
    /// Creates finite, non-negative pixel margins.
    pub fn new(above: f64, below: f64) -> Result<Self, PriceScaleError> {
        if !above.is_finite() || !below.is_finite() {
            return Err(PriceScaleError::NonFiniteMargins);
        }
        if above < 0.0 || below < 0.0 {
            return Err(PriceScaleError::InvalidPixelMargins);
        }

        Ok(Self { above, below })
    }

    /// Returns the pixel margin above the data range.
    pub const fn above(self) -> f64 {
        self.above
    }

    /// Returns the pixel margin below the data range.
    pub const fn below(self) -> f64 {
        self.below
    }

    /// Merges source margins by retaining the largest requirement on each side.
    pub fn merge(self, other: Self) -> Self {
        Self {
            above: self.above.max(other.above),
            below: self.below.max(other.below),
        }
    }
}
