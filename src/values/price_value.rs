use super::{ChartValue, FiniteValue, Ohlc};

/// A validated chart value that contributes minimum and maximum prices to autoscaling.
///
/// Implementations must return finite, ordered bounds and a finite reference value.
pub trait PriceValue: ChartValue {
    /// Returns the inclusive raw-price bounds represented by this value.
    fn price_bounds(&self) -> (f64, f64);

    /// Returns the value used as this observation's relative-price reference.
    ///
    /// OHLC values use their close, matching Lightweight Charts' first-value
    /// semantics for percentage and indexed-to-100 price scales.
    fn reference_value(&self) -> f64;
}

impl PriceValue for FiniteValue {
    fn price_bounds(&self) -> (f64, f64) {
        let value = self.get();
        (value, value)
    }

    fn reference_value(&self) -> f64 {
        self.get()
    }
}

impl PriceValue for Ohlc {
    fn price_bounds(&self) -> (f64, f64) {
        (self.low(), self.high())
    }

    fn reference_value(&self) -> f64 {
        self.close()
    }
}
