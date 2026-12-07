use crate::data::DataError;

use super::{ChartValue, FiniteValue};

/// Validated open-high-low-close observation values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ohlc {
    open: FiniteValue,
    high: FiniteValue,
    low: FiniteValue,
    close: FiniteValue,
}

impl Ohlc {
    pub fn new(open: f64, high: f64, low: f64, close: f64) -> Result<Self, DataError> {
        let value = Self {
            open: FiniteValue::new(open)?,
            high: FiniteValue::new(high)?,
            low: FiniteValue::new(low)?,
            close: FiniteValue::new(close)?,
        };

        if value.high.get() < value.low.get()
            || value.high.get() < value.open.get()
            || value.high.get() < value.close.get()
            || value.low.get() > value.open.get()
            || value.low.get() > value.close.get()
        {
            return Err(DataError::InvalidOhlc);
        }

        Ok(value)
    }

    pub const fn open(self) -> f64 {
        self.open.get()
    }
    pub const fn high(self) -> f64 {
        self.high.get()
    }
    pub const fn low(self) -> f64 {
        self.low.get()
    }
    pub const fn close(self) -> f64 {
        self.close.get()
    }
}

impl ChartValue for Ohlc {
    fn validate(&self) -> Result<(), DataError> {
        Self::new(self.open(), self.high(), self.low(), self.close()).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_ohlc_values() {
        let candle = Ohlc::new(10.0, 14.0, 8.0, 12.0).unwrap();
        assert_eq!(candle.high(), 14.0);
    }

    #[test]
    fn rejects_invalid_ohlc_relationships() {
        assert!(matches!(
            Ohlc::new(10.0, 9.0, 8.0, 11.0),
            Err(DataError::InvalidOhlc)
        ));
        assert!(matches!(
            Ohlc::new(10.0, 12.0, 11.0, 9.0),
            Err(DataError::InvalidOhlc)
        ));
        assert!(matches!(
            Ohlc::new(10.0, f64::NAN, 8.0, 9.0),
            Err(DataError::NonFiniteValue)
        ));
    }
}
