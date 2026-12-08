use super::{ChartValue, FiniteValue, Ohlc};

/// A validated chart value that contributes minimum and maximum prices to autoscaling.
///
/// Implementations must return finite bounds with the minimum no greater than the maximum.
pub trait PriceValue: ChartValue {
    /// Returns the inclusive raw-price bounds represented by this value.
    fn price_bounds(&self) -> (f64, f64);
}

impl PriceValue for FiniteValue {
    fn price_bounds(&self) -> (f64, f64) {
        let value = self.get();
        (value, value)
    }
}

impl PriceValue for Ohlc {
    fn price_bounds(&self) -> (f64, f64) {
        (self.low(), self.high())
    }
}
