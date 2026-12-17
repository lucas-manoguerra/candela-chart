use super::{IndicatorError, validate_time_order};
use crate::{data::Observation, values::FiniteValue};

/// Exponential moving average using an initial simple-average seed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExponentialMovingAverage {
    period: usize,
}

impl ExponentialMovingAverage {
    /// Creates an exponential moving average with a non-zero lookback period.
    pub fn new(period: usize) -> Result<Self, IndicatorError> {
        if period == 0 {
            return Err(IndicatorError::InvalidPeriod);
        }
        Ok(Self { period })
    }

    /// Returns the lookback period used for the initial seed.
    pub const fn period(self) -> usize {
        self.period
    }

    /// Calculates EMA with alpha 2 / (period + 1) and an SMA seed.
    ///
    /// The first output appears at the period-th consecutive non-whitespace
    /// observation. Whitespace resets both seed and smoothing state.
    pub fn calculate(
        self,
        observations: &[Observation<FiniteValue>],
    ) -> Result<Vec<Observation<FiniteValue>>, IndicatorError> {
        validate_time_order(observations)?;
        let mut result = Vec::with_capacity(observations.len());
        let mut seed_sum = 0.0_f64;
        let mut seed_count = 0_usize;
        let mut previous_ema: Option<f64> = None;
        let alpha = 2.0 / (self.period as f64 + 1.0);

        for observation in observations {
            let Some(value) = observation.value_ref().map(|value| value.get()) else {
                seed_sum = 0.0;
                seed_count = 0;
                previous_ema = None;
                result.push(Observation::whitespace(observation.time()));
                continue;
            };

            let ema = if let Some(previous) = previous_ema {
                previous + alpha * (value - previous)
            } else {
                seed_sum += value;
                if !seed_sum.is_finite() {
                    return Err(IndicatorError::NonFiniteCalculation);
                }
                seed_count += 1;
                if seed_count < self.period {
                    result.push(Observation::whitespace(observation.time()));
                    continue;
                }
                seed_sum / self.period as f64
            };

            if !ema.is_finite() {
                return Err(IndicatorError::NonFiniteCalculation);
            }
            previous_ema = Some(ema);
            result.push(Observation::value(
                observation.time(),
                FiniteValue::new(ema)?,
            )?);
        }
        Ok(result)
    }
}
