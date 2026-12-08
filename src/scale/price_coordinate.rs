use super::PriceScaleError;

/// A finite vertical coordinate in plot-local pixel space.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct PriceCoordinate(f64);

impl PriceCoordinate {
    /// Creates a finite plot-local vertical coordinate.
    pub fn new(value: f64) -> Result<Self, PriceScaleError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(PriceScaleError::NonFiniteCoordinate)
        }
    }

    /// Returns the coordinate in plot-local pixels.
    pub const fn get(self) -> f64 {
        self.0
    }
}
