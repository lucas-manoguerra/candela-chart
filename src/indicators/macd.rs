use super::{ExponentialMovingAverage, IndicatorError, validate_time_order};
use crate::{data::Observation, values::FiniteValue};

/// MACD configuration with fast, slow, and signal EMA periods.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MovingAverageConvergenceDivergence {
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
}

/// Timestamp-aligned MACD line, signal line, and histogram observations.
#[derive(Clone, Debug, PartialEq)]
pub struct MovingAverageConvergenceDivergenceOutput {
    macd_line: Vec<Observation<FiniteValue>>,
    signal_line: Vec<Observation<FiniteValue>>,
    histogram: Vec<Observation<FiniteValue>>,
}

impl MovingAverageConvergenceDivergenceOutput {
    /// Returns the fast-minus-slow EMA series.
    pub fn macd_line(&self) -> &[Observation<FiniteValue>] {
        &self.macd_line
    }
    /// Returns the EMA of the MACD line.
    pub fn signal_line(&self) -> &[Observation<FiniteValue>] {
        &self.signal_line
    }
    /// Returns MACD line minus signal line.
    pub fn histogram(&self) -> &[Observation<FiniteValue>] {
        &self.histogram
    }
}

impl MovingAverageConvergenceDivergence {
    /// Creates MACD; fast must be non-zero and smaller than slow.
    pub fn new(
        fast_period: usize,
        slow_period: usize,
        signal_period: usize,
    ) -> Result<Self, IndicatorError> {
        if fast_period == 0 || slow_period == 0 || signal_period == 0 {
            return Err(IndicatorError::InvalidPeriod);
        }
        if fast_period >= slow_period {
            return Err(IndicatorError::InvalidMacdPeriods);
        }
        Ok(Self {
            fast_period,
            slow_period,
            signal_period,
        })
    }

    /// Returns the fast EMA period.
    pub const fn fast_period(self) -> usize {
        self.fast_period
    }
    /// Returns the slow EMA period.
    pub const fn slow_period(self) -> usize {
        self.slow_period
    }
    /// Returns the signal EMA period.
    pub const fn signal_period(self) -> usize {
        self.signal_period
    }

    /// Calculates timestamp-aligned MACD, signal, and histogram series.
    ///
    /// Fast and slow EMAs use SMA seeds. The signal EMA is seeded from the
    /// first signal-period consecutive defined MACD values. Input whitespace
    /// resets all calculations; warm-up positions remain explicit whitespace.
    pub fn calculate(
        self,
        observations: &[Observation<FiniteValue>],
    ) -> Result<MovingAverageConvergenceDivergenceOutput, IndicatorError> {
        validate_time_order(observations)?;
        let fast = ExponentialMovingAverage::new(self.fast_period)?.calculate(observations)?;
        let slow = ExponentialMovingAverage::new(self.slow_period)?.calculate(observations)?;

        let mut macd_line = Vec::with_capacity(observations.len());
        for (fast_observation, slow_observation) in fast.iter().zip(&slow) {
            let value = match (fast_observation.value_ref(), slow_observation.value_ref()) {
                (Some(fast), Some(slow)) => {
                    let difference = fast.get() - slow.get();
                    if !difference.is_finite() {
                        return Err(IndicatorError::NonFiniteCalculation);
                    }
                    Some(FiniteValue::new(difference)?)
                }
                _ => None,
            };
            macd_line.push(match value {
                Some(value) => Observation::value(fast_observation.time(), value)?,
                None => Observation::whitespace(fast_observation.time()),
            });
        }

        let signal_line =
            ExponentialMovingAverage::new(self.signal_period)?.calculate(&macd_line)?;
        let mut histogram = Vec::with_capacity(observations.len());
        for (macd, signal) in macd_line.iter().zip(&signal_line) {
            let value = match (macd.value_ref(), signal.value_ref()) {
                (Some(macd), Some(signal)) => {
                    let difference = macd.get() - signal.get();
                    if !difference.is_finite() {
                        return Err(IndicatorError::NonFiniteCalculation);
                    }
                    Some(FiniteValue::new(difference)?)
                }
                _ => None,
            };
            histogram.push(match value {
                Some(value) => Observation::value(macd.time(), value)?,
                None => Observation::whitespace(macd.time()),
            });
        }

        Ok(MovingAverageConvergenceDivergenceOutput {
            macd_line,
            signal_line,
            histogram,
        })
    }
}
