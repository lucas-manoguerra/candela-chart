//! Stateful Wilder RSI calculation for append and last-observation updates.

use crate::{
    data::{DataError, Observation},
    time::TimePoint,
    values::FiniteValue,
};

use super::rsi::{RelativeStrengthIndexError, calculate_value};

/// Incremental Wilder RSI calculator.
///
/// Appending an observation is O(1). Updating the current (last) observation
/// restores the accumulator checkpoint from immediately before that point and
/// recalculates only that observation. Historical corrections require rebuilding
/// from the corrected history with the batch RelativeStrengthIndex::calculate API.
#[derive(Clone, Debug)]
pub struct IncrementalRelativeStrengthIndex {
    accumulator: RsiAccumulator,
    checkpoint_before_last: Option<RsiAccumulator>,
    last_time: Option<TimePoint>,
}

impl IncrementalRelativeStrengthIndex {
    /// Creates an incremental RSI calculator with a non-zero lookback period.
    pub fn new(period: usize) -> Result<Self, RelativeStrengthIndexError> {
        if period == 0 {
            return Err(RelativeStrengthIndexError::InvalidPeriod);
        }
        Ok(Self {
            accumulator: RsiAccumulator::new(period),
            checkpoint_before_last: None,
            last_time: None,
        })
    }

    /// Returns the configured number of consecutive price changes.
    pub const fn period(&self) -> usize {
        self.accumulator.period
    }

    /// Appends one observation and returns its RSI output.
    ///
    /// Input validation and arithmetic are transactional: on error, the
    /// calculator remains unchanged.
    pub fn push(
        &mut self,
        observation: Observation<FiniteValue>,
    ) -> Result<Observation<FiniteValue>, RelativeStrengthIndexError> {
        let mut next = self.accumulator;
        let output = next.advance(
            observation.time(),
            observation.value_ref().map(|value| value.get()),
        )?;
        self.checkpoint_before_last = Some(self.accumulator);
        self.accumulator = next;
        self.last_time = Some(observation.time());
        Ok(output)
    }

    /// Replaces the most recently appended observation and recalculates only it.
    ///
    /// The replacement must have exactly the same timestamp as the current
    /// last observation. This is intended for a still-forming market candle.
    pub fn replace_last(
        &mut self,
        observation: Observation<FiniteValue>,
    ) -> Result<Observation<FiniteValue>, RelativeStrengthIndexError> {
        if self.last_time != Some(observation.time()) {
            return Err(RelativeStrengthIndexError::InvalidReplacement);
        }
        let checkpoint = self
            .checkpoint_before_last
            .ok_or(RelativeStrengthIndexError::InvalidReplacement)?;
        let mut next = checkpoint;
        let output = next.advance(
            observation.time(),
            observation.value_ref().map(|value| value.get()),
        )?;
        self.accumulator = next;
        Ok(output)
    }

    /// Clears all accumulated prices and smoothing state.
    pub fn reset(&mut self) {
        self.accumulator.reset();
        self.checkpoint_before_last = None;
        self.last_time = None;
    }
}

#[derive(Clone, Copy, Debug)]
struct RsiAccumulator {
    period: usize,
    previous_time: Option<TimePoint>,
    previous_close: Option<f64>,
    seed_gain: f64,
    seed_loss: f64,
    seed_count: usize,
    average_gain: f64,
    average_loss: f64,
    initialized: bool,
}

impl RsiAccumulator {
    const fn new(period: usize) -> Self {
        Self {
            period,
            previous_time: None,
            previous_close: None,
            seed_gain: 0.0,
            seed_loss: 0.0,
            seed_count: 0,
            average_gain: 0.0,
            average_loss: 0.0,
            initialized: false,
        }
    }

    fn advance(
        &mut self,
        time: TimePoint,
        close: Option<f64>,
    ) -> Result<Observation<FiniteValue>, RelativeStrengthIndexError> {
        if let Some(previous) = self.previous_time {
            match previous.cmp_same_domain(time) {
                None => return Err(DataError::MixedTimeDomains.into()),
                Some(core::cmp::Ordering::Less) => {}
                Some(core::cmp::Ordering::Equal | core::cmp::Ordering::Greater) => {
                    return Err(DataError::NonIncreasingTime.into());
                }
            }
        }
        self.previous_time = Some(time);

        let Some(close) = close else {
            self.reset_smoothing();
            return Ok(Observation::whitespace(time));
        };
        let Some(previous) = self.previous_close.replace(close) else {
            return Ok(Observation::whitespace(time));
        };

        let change = close - previous;
        if !change.is_finite() {
            return Err(RelativeStrengthIndexError::NonFiniteCalculation);
        }
        let gain = change.max(0.0);
        let loss = (-change).max(0.0);

        if !self.initialized {
            self.seed_gain += gain;
            self.seed_loss += loss;
            self.seed_count += 1;
            if !self.seed_gain.is_finite() || !self.seed_loss.is_finite() {
                return Err(RelativeStrengthIndexError::NonFiniteCalculation);
            }
            if self.seed_count < self.period {
                return Ok(Observation::whitespace(time));
            }
            let period = self.period as f64;
            self.average_gain = self.seed_gain / period;
            self.average_loss = self.seed_loss / period;
            self.initialized = true;
        } else {
            let period = self.period as f64;
            self.average_gain = self.average_gain - self.average_gain / period + gain / period;
            self.average_loss = self.average_loss - self.average_loss / period + loss / period;
        }

        let value = calculate_value(self.average_gain, self.average_loss)?;
        Ok(Observation::value(time, FiniteValue::new(value)?)?)
    }

    fn reset(&mut self) {
        self.previous_time = None;
        self.reset_smoothing();
    }

    fn reset_smoothing(&mut self) {
        self.previous_close = None;
        self.seed_gain = 0.0;
        self.seed_loss = 0.0;
        self.seed_count = 0;
        self.average_gain = 0.0;
        self.average_loss = 0.0;
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{indicators::RelativeStrengthIndex, time::UtcTimestamp};

    fn observation(index: i64, value: Option<f64>) -> Observation<FiniteValue> {
        let time = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(index).unwrap());
        match value {
            Some(value) => Observation::value(time, FiniteValue::new(value).unwrap()).unwrap(),
            None => Observation::whitespace(time),
        }
    }

    fn value(observation: &Observation<FiniteValue>) -> Option<f64> {
        observation.value_ref().map(|value| value.get())
    }

    #[test]
    fn incremental_output_matches_batch_calculation() {
        let inputs = [
            Some(10.0),
            Some(11.0),
            Some(12.0),
            Some(11.0),
            Some(12.0),
            Some(13.0),
            Some(12.0),
            None,
            Some(8.0),
            Some(9.0),
            Some(7.0),
            Some(8.0),
            Some(10.0),
        ];
        let observations = inputs
            .iter()
            .enumerate()
            .map(|(index, close)| observation(index as i64, *close))
            .collect::<Vec<_>>();
        let expected = RelativeStrengthIndex::new(2)
            .unwrap()
            .calculate(&observations)
            .unwrap();
        let mut incremental = IncrementalRelativeStrengthIndex::new(2).unwrap();
        let actual = observations
            .into_iter()
            .map(|input| incremental.push(input).unwrap())
            .collect::<Vec<_>>();

        assert_eq!(
            actual.iter().map(value).collect::<Vec<_>>(),
            expected.iter().map(value).collect::<Vec<_>>()
        );
    }

    #[test]
    fn replacing_last_observation_does_not_double_count_the_change() {
        let mut rsi = IncrementalRelativeStrengthIndex::new(2).unwrap();
        rsi.push(observation(0, Some(10.0))).unwrap();
        rsi.push(observation(1, Some(11.0))).unwrap();
        rsi.push(observation(2, Some(12.0))).unwrap();
        let updated = rsi.replace_last(observation(2, Some(9.0))).unwrap();
        let expected = RelativeStrengthIndex::new(2)
            .unwrap()
            .calculate(&[
                observation(0, Some(10.0)),
                observation(1, Some(11.0)),
                observation(2, Some(9.0)),
            ])
            .unwrap();
        assert_eq!(value(&updated), value(expected.last().unwrap()));
    }

    #[test]
    fn rejects_wrong_timestamp_without_mutating_state() {
        let mut rsi = IncrementalRelativeStrengthIndex::new(2).unwrap();
        rsi.push(observation(0, Some(10.0))).unwrap();
        rsi.push(observation(1, Some(11.0))).unwrap();
        assert_eq!(
            rsi.replace_last(observation(2, Some(12.0))),
            Err(RelativeStrengthIndexError::InvalidReplacement)
        );
        assert_eq!(
            value(&rsi.push(observation(2, Some(12.0))).unwrap()),
            Some(100.0)
        );
    }

    #[test]
    fn repeated_last_replacements_match_a_fresh_batch_calculation() {
        let mut rsi = IncrementalRelativeStrengthIndex::new(3).unwrap();
        for (index, close) in [(0, 10.0), (1, 12.0), (2, 11.0), (3, 14.0)] {
            rsi.push(observation(index, Some(close))).unwrap();
        }

        let first = rsi.replace_last(observation(3, Some(8.0))).unwrap();
        let second = rsi.replace_last(observation(3, Some(15.0))).unwrap();
        let expected = RelativeStrengthIndex::new(3)
            .unwrap()
            .calculate(&[
                observation(0, Some(10.0)),
                observation(1, Some(12.0)),
                observation(2, Some(11.0)),
                observation(3, Some(15.0)),
            ])
            .unwrap();

        assert_ne!(value(&first), value(&second));
        assert_eq!(value(&second), value(expected.last().unwrap()));
    }

    #[test]
    fn whitespace_resets_state_and_can_be_replaced() {
        let mut rsi = IncrementalRelativeStrengthIndex::new(2).unwrap();
        rsi.push(observation(0, Some(10.0))).unwrap();
        rsi.push(observation(1, Some(12.0))).unwrap();
        rsi.push(observation(2, None)).unwrap();

        let replacement = rsi.replace_last(observation(2, Some(14.0))).unwrap();
        assert_eq!(value(&replacement), None);
        assert_eq!(
            value(&rsi.push(observation(3, Some(16.0))).unwrap()),
            None
        );
        assert_eq!(
            value(&rsi.push(observation(4, Some(18.0))).unwrap()),
            Some(100.0)
        );
    }

    #[test]
    fn rejects_zero_period() {
        assert_eq!(
            IncrementalRelativeStrengthIndex::new(0).map(|_| ()),
            Err(RelativeStrengthIndexError::InvalidPeriod)
        );
    }

    #[test]
    fn failed_append_is_transactional() {
        let mut rsi = IncrementalRelativeStrengthIndex::new(2).unwrap();
        rsi.push(observation(0, Some(10.0))).unwrap();
        rsi.push(observation(1, Some(11.0))).unwrap();
        assert_eq!(
            rsi.push(observation(1, Some(12.0))),
            Err(RelativeStrengthIndexError::Data(
                DataError::NonIncreasingTime
            ))
        );
        assert_eq!(
            value(&rsi.push(observation(2, Some(12.0))).unwrap()),
            Some(100.0)
        );
    }
}
