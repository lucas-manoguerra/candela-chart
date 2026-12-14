use super::ChartValue;

/// A chart value that exposes one scalar coordinate for histogram rendering.
pub trait ScalarValue: ChartValue {
    fn scalar_value(&self) -> f64;
}
