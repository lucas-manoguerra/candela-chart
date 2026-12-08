use super::PriceScaleError;

/// A finite, strictly increasing range in transformed price-scale space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleRange {
    min: f64,
    max: f64,
}

impl PriceScaleRange {
    /// Creates a finite, strictly increasing logical price range.
    pub fn new(min: f64, max: f64) -> Result<Self, PriceScaleError> {
        if !min.is_finite() || !max.is_finite() {
            return Err(PriceScaleError::NonFinitePrice);
        }
        let span = max - min;
        if !span.is_finite() {
            return Err(PriceScaleError::NonFiniteRangeSpan);
        }
        if span <= 0.0 {
            return Err(PriceScaleError::InvalidPriceRange);
        }

        Ok(Self { min, max })
    }

    /// Creates a coordinate range from non-degenerate transformed bounds.
    pub fn from_bounds(bounds: super::PriceScaleRangeBounds) -> Result<Self, PriceScaleError> {
        Self::new(bounds.min(), bounds.max())
    }

    /// Returns the inclusive lower logical price bound.
    pub const fn min(self) -> f64 {
        self.min
    }

    /// Returns the inclusive upper logical price bound.
    pub const fn max(self) -> f64 {
        self.max
    }

    /// Returns the finite distance between the range endpoints.
    pub fn span(self) -> f64 {
        self.max - self.min
    }
}
