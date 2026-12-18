//! Renderer-neutral technical indicator calculations.
mod ema;
mod error;
mod incremental_rsi;
mod macd;
mod rsi;
mod sma;

pub use ema::ExponentialMovingAverage;
pub use error::IndicatorError;
pub use incremental_rsi::IncrementalRelativeStrengthIndex;
pub use macd::{MovingAverageConvergenceDivergence, MovingAverageConvergenceDivergenceOutput};
pub use rsi::{RelativeStrengthIndex, RelativeStrengthIndexError};
pub use sma::SimpleMovingAverage;

use crate::{
    data::{DataError, Observation},
    time::TimePoint,
    values::FiniteValue,
};

pub(super) fn validate_time_order(
    observations: &[Observation<FiniteValue>],
) -> Result<(), IndicatorError> {
    let mut previous_time: Option<TimePoint> = None;
    for observation in observations {
        if let Some(previous) = previous_time {
            match previous.cmp_same_domain(observation.time()) {
                None => return Err(DataError::MixedTimeDomains.into()),
                Some(core::cmp::Ordering::Less) => {}
                Some(core::cmp::Ordering::Equal | core::cmp::Ordering::Greater) => {
                    return Err(DataError::NonIncreasingTime.into());
                }
            }
        }
        previous_time = Some(observation.time());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
