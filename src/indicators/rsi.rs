use core::cmp::Ordering;

use thiserror::Error;

use crate::{
    data::{DataError, Observation},
    time::TimePoint,
    values::FiniteValue,
};

/// Wilder-smoothed Relative Strength Index configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RelativeStrengthIndex {
    period: usize,
}

impl RelativeStrengthIndex {
    /// Creates an RSI calculator with a non-zero lookback period.
    pub fn new(period: usize) -> Result<Self, RelativeStrengthIndexError> {
        if period == 0 {
            return Err(RelativeStrengthIndexError::InvalidPeriod);
        }
        Ok(Self { period })
    }

    /// Returns the number of consecutive price changes used by the calculation.
    pub const fn period(self) -> usize {
        self.period
    }

    /// Calculates RSI from ordered close-price observations.
    ///
    /// Output timestamps exactly match the input. Whitespace observations reset
    /// the smoothing window; warm-up positions and input whitespace remain
    /// explicit whitespace in the result. The first RSI value therefore appears
    /// after `period` consecutive price changes.
    pub fn calculate(
        self,
        closes: &[Observation<FiniteValue>],
    ) -> Result<Vec<Observation<FiniteValue>>, RelativeStrengthIndexError> {
        let mut result = Vec::with_capacity(closes.len());
        let mut previous_time: Option<TimePoint> = None;
        let mut previous_close = None;
        let mut seed_gain = 0.0;
        let mut seed_loss = 0.0;
        let mut seed_count = 0_usize;
        let mut average_gain = 0.0;
        let mut average_loss = 0.0;
        let mut initialized = false;

        for observation in closes {
            if let Some(previous) = previous_time {
                match previous.cmp_same_domain(observation.time()) {
                    None => return Err(DataError::MixedTimeDomains.into()),
                    Some(Ordering::Less) => {}
                    Some(Ordering::Equal | Ordering::Greater) => {
                        return Err(DataError::NonIncreasingTime.into());
                    }
                }
            }
            previous_time = Some(observation.time());
            let Some(close) = observation.value_ref().map(|value| value.get()) else {
                result.push(Observation::whitespace(observation.time()));
                previous_close = None;
                seed_gain = 0.0;
                seed_loss = 0.0;
                seed_count = 0;
                average_gain = 0.0;
                average_loss = 0.0;
                initialized = false;
                continue;
            };

            let Some(previous) = previous_close.replace(close) else {
                result.push(Observation::whitespace(observation.time()));
                continue;
            };

            let change = close - previous;
            if !change.is_finite() {
                return Err(RelativeStrengthIndexError::NonFiniteCalculation);
            }
            let gain = change.max(0.0);
            let loss = (-change).max(0.0);

            if !initialized {
                seed_gain += gain;
                seed_loss += loss;
                seed_count += 1;
                if !seed_gain.is_finite() || !seed_loss.is_finite() {
                    return Err(RelativeStrengthIndexError::NonFiniteCalculation);
                }
                if seed_count < self.period {
                    result.push(Observation::whitespace(observation.time()));
                    continue;
                }
                let period = self.period as f64;
                average_gain = seed_gain / period;
                average_loss = seed_loss / period;
                initialized = true;
            } else {
                let period = self.period as f64;
                average_gain = average_gain - average_gain / period + gain / period;
                average_loss = average_loss - average_loss / period + loss / period;
            }

            let value = calculate_value(average_gain, average_loss)?;
            result.push(Observation::value(
                observation.time(),
                FiniteValue::new(value)?,
            )?);
        }

        Ok(result)
    }
}

pub(super) fn calculate_value(
    average_gain: f64,
    average_loss: f64,
) -> Result<f64, RelativeStrengthIndexError> {
    if !average_gain.is_finite() || !average_loss.is_finite() {
        return Err(RelativeStrengthIndexError::NonFiniteCalculation);
    }
    if average_gain == 0.0 && average_loss == 0.0 {
        return Ok(50.0);
    }
    if average_loss == 0.0 {
        return Ok(100.0);
    }
    if average_gain == 0.0 {
        return Ok(0.0);
    }

    // Normalize before summing to avoid overflow for large finite averages.
    let scale = average_gain.max(average_loss);
    let gain = average_gain / scale;
    let loss = average_loss / scale;
    Ok(100.0 * gain / (gain + loss))
}

/// Errors produced while configuring or calculating Wilder RSI.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum RelativeStrengthIndexError {
    /// The lookback period must be positive.
    #[error("RSI period must be greater than zero")]
    InvalidPeriod,
    /// An intermediate arithmetic result exceeded the finite chart domain.
    #[error("RSI calculation produced a non-finite intermediate value")]
    NonFiniteCalculation,
    /// A last-observation replacement did not target the current last timestamp.
    #[error("RSI replacement must target the current last observation")]
    InvalidReplacement,
    /// Input/output observation validation failed.
    #[error(transparent)]
    Data(#[from] DataError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{TimePoint, UtcTimestamp};

    fn observations(values: &[Option<f64>]) -> Vec<Observation<FiniteValue>> {
        values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let time = TimePoint::UtcTimestamp(
                    UtcTimestamp::from_unix_milliseconds(index as i64).unwrap(),
                );
                match value {
                    Some(value) => {
                        Observation::value(time, FiniteValue::new(*value).unwrap()).unwrap()
                    }
                    None => Observation::whitespace(time),
                }
            })
            .collect()
    }

    fn values(result: &[Observation<FiniteValue>]) -> Vec<Option<f64>> {
        result
            .iter()
            .map(|observation| observation.value_ref().map(|value| value.get()))
            .collect()
    }

    #[test]
    fn rejects_zero_period() {
        assert_eq!(
            RelativeStrengthIndex::new(0),
            Err(RelativeStrengthIndexError::InvalidPeriod)
        );
    }

    #[test]
    fn preserves_warmup_and_calculates_wilder_rsi() {
        let input = observations(&[Some(10.0), Some(11.0), Some(12.0), Some(11.0), Some(12.0)]);
        let result = RelativeStrengthIndex::new(2)
            .unwrap()
            .calculate(&input)
            .unwrap();
        assert_eq!(
            values(&result),
            vec![None, None, Some(100.0), Some(50.0), Some(75.0)]
        );
        assert_eq!(
            result.iter().map(Observation::time).collect::<Vec<_>>(),
            input.iter().map(Observation::time).collect::<Vec<_>>()
        );
    }

    #[test]
    fn handles_flat_rising_and_falling_series() {
        let rsi = RelativeStrengthIndex::new(2).unwrap();
        assert_eq!(
            values(
                &rsi.calculate(&observations(&[Some(4.0), Some(4.0), Some(4.0)]))
                    .unwrap()
            ),
            vec![None, None, Some(50.0)]
        );
        assert_eq!(
            values(
                &rsi.calculate(&observations(&[Some(1.0), Some(2.0), Some(3.0)]))
                    .unwrap()
            ),
            vec![None, None, Some(100.0)]
        );
        assert_eq!(
            values(
                &rsi.calculate(&observations(&[Some(3.0), Some(2.0), Some(1.0)]))
                    .unwrap()
            ),
            vec![None, None, Some(0.0)]
        );
    }

    #[test]
    fn whitespace_resets_the_smoothing_window() {
        let input = observations(&[
            Some(1.0),
            Some(2.0),
            Some(3.0),
            None,
            Some(4.0),
            Some(5.0),
            Some(6.0),
        ]);
        let result = RelativeStrengthIndex::new(2)
            .unwrap()
            .calculate(&input)
            .unwrap();
        assert_eq!(
            values(&result),
            vec![None, None, Some(100.0), None, None, None, Some(100.0)]
        );
    }

    #[test]
    fn rejects_non_increasing_input_times() {
        let mut input = observations(&[Some(1.0), Some(2.0)]);
        input.swap(0, 1);
        assert_eq!(
            RelativeStrengthIndex::new(1).unwrap().calculate(&input),
            Err(RelativeStrengthIndexError::Data(
                DataError::NonIncreasingTime
            ))
        );
    }
}
