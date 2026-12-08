use super::PriceScaleError;
use crate::values::FiniteValue;

/// A finite, strictly increasing range of raw price values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceRange {
    min: FiniteValue,
    max: FiniteValue,
}

impl PriceRange {
    /// Creates a price range with finite, strictly increasing endpoints.
    pub fn new(min: f64, max: f64) -> Result<Self, PriceScaleError> {
        let min = FiniteValue::new(min).map_err(|_| PriceScaleError::NonFinitePrice)?;
        let max = FiniteValue::new(max).map_err(|_| PriceScaleError::NonFinitePrice)?;
        let span = max.get() - min.get();

        if !span.is_finite() {
            return Err(PriceScaleError::NonFiniteRangeSpan);
        }
        if span <= 0.0 {
            return Err(PriceScaleError::InvalidPriceRange);
        }

        Ok(Self { min, max })
    }

    /// Returns the inclusive lower price bound.
    pub const fn min(self) -> f64 {
        self.min.get()
    }

    /// Returns the inclusive upper price bound.
    pub const fn max(self) -> f64 {
        self.max.get()
    }

    /// Returns the finite difference between the range endpoints.
    pub fn span(self) -> f64 {
        self.max() - self.min()
    }
}
