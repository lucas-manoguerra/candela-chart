use crate::data::DataError;

use super::{ChartValue, ScalarValue};

/// A finite floating-point value suitable for chart coordinates.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct FiniteValue(f64);

impl FiniteValue {
    pub fn new(value: f64) -> Result<Self, DataError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(DataError::NonFiniteValue)
        }
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

impl ScalarValue for FiniteValue {
    fn scalar_value(&self) -> f64 {
        self.0
    }
}

impl ChartValue for FiniteValue {
    fn validate(&self) -> Result<(), DataError> {
        if self.0.is_finite() {
            Ok(())
        } else {
            Err(DataError::NonFiniteValue)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_finite_values_and_rejects_non_finite_values() {
        assert_eq!(FiniteValue::new(12.5).unwrap().get(), 12.5);
        assert!(FiniteValue::new(f64::NAN).is_err());
        assert!(FiniteValue::new(f64::INFINITY).is_err());
        assert!(FiniteValue::new(f64::NEG_INFINITY).is_err());
    }
}
