use super::{IndicatorError, validate_time_order};
use crate::{data::Observation, values::FiniteValue};
use std::collections::VecDeque;

/// Simple moving average over a fixed number of consecutive observations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SimpleMovingAverage {
    period: usize,
}

impl SimpleMovingAverage {
    /// Creates a simple moving average with a non-zero lookback period.
    pub fn new(period: usize) -> Result<Self, IndicatorError> {
        if period == 0 {
            return Err(IndicatorError::InvalidPeriod);
        }
        Ok(Self { period })
    }

    /// Returns the number of consecutive observations in the averaging window.
    pub const fn period(self) -> usize {
        self.period
    }

    /// Calculates the moving average while preserving every input timestamp.
    ///
    /// The first value appears after period consecutive non-whitespace observations.
    /// Whitespace resets the window and remains whitespace in the output.
    pub fn calculate(
        self,
        observations: &[Observation<FiniteValue>],
    ) -> Result<Vec<Observation<FiniteValue>>, IndicatorError> {
        validate_time_order(observations)?;
        let mut result = Vec::with_capacity(observations.len());
        let mut window = VecDeque::new();
        let mut sum = 0.0_f64;

        for observation in observations {
            let Some(value) = observation.value_ref().map(|value| value.get()) else {
                window.clear();
                sum = 0.0;
                result.push(Observation::whitespace(observation.time()));
                continue;
            };

            if window.len() == self.period {
                let Some(oldest) = window.pop_front() else {
                    return Err(IndicatorError::NonFiniteCalculation);
                };
                sum -= oldest;
                if !sum.is_finite() {
                    return Err(IndicatorError::NonFiniteCalculation);
                }
            }

            window.push_back(value);
            sum += value;
            if !sum.is_finite() {
                return Err(IndicatorError::NonFiniteCalculation);
            }

            if window.len() == self.period {
                let average = sum / self.period as f64;
                result.push(Observation::value(
                    observation.time(),
                    FiniteValue::new(average)?,
                )?);
            } else {
                result.push(Observation::whitespace(observation.time()));
            }
        }
        Ok(result)
    }
}
