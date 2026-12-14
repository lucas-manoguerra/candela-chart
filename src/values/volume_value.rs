use crate::data::DataError;

use super::{ChartValue, ScalarValue};

/// A finite, non-negative volume observation.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct VolumeValue(f64);

impl VolumeValue {
    pub fn new(value: f64) -> Result<Self, DataError> {
        if !value.is_finite() {
            return Err(DataError::NonFiniteValue);
        }
        if value < 0.0 {
            return Err(DataError::NegativeVolume);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

impl ChartValue for VolumeValue {
    fn validate(&self) -> Result<(), DataError> {
        if !self.0.is_finite() {
            return Err(DataError::NonFiniteValue);
        }
        if self.0 < 0.0 {
            return Err(DataError::NegativeVolume);
        }
        Ok(())
    }
}

impl ScalarValue for VolumeValue {
    fn scalar_value(&self) -> f64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_zero_and_positive_volume() {
        assert_eq!(VolumeValue::new(0.0).unwrap().get(), 0.0);
        assert_eq!(VolumeValue::new(12_500.5).unwrap().get(), 12_500.5);
    }

    #[test]
    fn rejects_negative_and_non_finite_volume() {
        assert_eq!(
            VolumeValue::new(-0.01),
            Err(DataError::NegativeVolume)
        );
        assert_eq!(
            VolumeValue::new(f64::NAN),
            Err(DataError::NonFiniteValue)
        );
        assert_eq!(
            VolumeValue::new(f64::INFINITY),
            Err(DataError::NonFiniteValue)
        );
    }
}
