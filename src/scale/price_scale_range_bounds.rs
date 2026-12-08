use super::PriceScaleError;

/// Inclusive minimum and maximum values after a series PriceTransform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleRangeBounds {
    min: f64,
    max: f64,
}

impl PriceScaleRangeBounds {
    /// Creates finite inclusive logical bounds, allowing a single-point range.
    pub fn new(min: f64, max: f64) -> Result<Self, PriceScaleError> {
        if !min.is_finite() || !max.is_finite() {
            return Err(PriceScaleError::NonFiniteResult);
        }
        if min > max {
            return Err(PriceScaleError::InvalidPriceRange);
        }
        if !(max - min).is_finite() {
            return Err(PriceScaleError::NonFiniteRangeSpan);
        }

        Ok(Self { min, max })
    }

    /// Returns the inclusive lower logical bound.
    pub const fn min(self) -> f64 {
        self.min
    }

    /// Returns the inclusive upper logical bound.
    pub const fn max(self) -> f64 {
        self.max
    }

    /// Returns the distance between the inclusive endpoints.
    pub fn span(self) -> f64 {
        self.max - self.min
    }

    /// Returns whether all included logical values are equal.
    pub fn is_degenerate(self) -> bool {
        self.min == self.max
    }

    /// Merges transformed bounds without losing either endpoint.
    pub fn merge(self, other: Self) -> Result<Self, PriceScaleError> {
        Self::new(self.min.min(other.min), self.max.max(other.max))
    }
}
