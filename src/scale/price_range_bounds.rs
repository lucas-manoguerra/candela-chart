use super::PriceScaleError;

/// Inclusive minimum and maximum raw prices contributed by chart data.
///
/// Equal endpoints are valid here because a single observed price is a
/// legitimate autoscale result. A non-degenerate PriceScaleRange is required later
/// when converting prices to pixel coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceRangeBounds {
    min: f64,
    max: f64,
}

impl PriceRangeBounds {
    /// Creates finite inclusive bounds, allowing a single-point range.
    pub fn new(min: f64, max: f64) -> Result<Self, PriceScaleError> {
        if !min.is_finite() || !max.is_finite() {
            return Err(PriceScaleError::NonFinitePrice);
        }
        if min > max {
            return Err(PriceScaleError::InvalidPriceRange);
        }
        if !(max - min).is_finite() {
            return Err(PriceScaleError::NonFiniteRangeSpan);
        }

        Ok(Self { min, max })
    }

    /// Returns the inclusive lower price bound.
    pub const fn min(self) -> f64 {
        self.min
    }

    /// Returns the inclusive upper price bound.
    pub const fn max(self) -> f64 {
        self.max
    }

    /// Returns the distance between the inclusive endpoints.
    pub fn span(self) -> f64 {
        self.max - self.min
    }

    /// Returns whether all included values share one price.
    pub fn is_degenerate(self) -> bool {
        self.min == self.max
    }

    /// Merges two inclusive ranges without losing either endpoint.
    pub fn merge(self, other: Self) -> Result<Self, PriceScaleError> {
        Self::new(self.min.min(other.min), self.max.max(other.max))
    }
}
