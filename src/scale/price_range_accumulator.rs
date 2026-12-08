use core::ops::Range;

use crate::{data::Observation, values::PriceValue};

use super::{PriceRangeBounds, PriceScaleError};

/// Incrementally aggregates raw price extrema from one or more series.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceRangeAccumulator {
    bounds: Option<PriceRangeBounds>,
}

impl PriceRangeAccumulator {
    /// Includes one validated chart value, using its full price bounds.
    pub fn include_value<T: PriceValue>(&mut self, value: &T) -> Result<(), PriceScaleError> {
        value.validate()?;
        let (min, max) = value.price_bounds();
        self.include_bounds(PriceRangeBounds::new(min, max)?)
    }

    /// Includes precomputed bounds, for example from another series accumulator.
    pub fn include_bounds(&mut self, bounds: PriceRangeBounds) -> Result<(), PriceScaleError> {
        let merged = match self.bounds {
            Some(current) => current.merge(bounds)?,
            None => bounds,
        };
        self.bounds = Some(merged);
        Ok(())
    }

    /// Includes non-whitespace observations in a half-open visible index range.
    ///
    /// The operation is transactional: an invalid range or value leaves the
    /// accumulator unchanged. The end index is exclusive.
    pub fn include_observations<T: PriceValue>(
        &mut self,
        observations: &[Observation<T>],
        visible: Range<usize>,
    ) -> Result<(), PriceScaleError> {
        if visible.start > visible.end || visible.end > observations.len() {
            return Err(PriceScaleError::InvalidObservationRange);
        }

        let mut candidate = *self;
        for observation in &observations[visible] {
            if let Some(value) = observation.value_ref() {
                candidate.include_value(value)?;
            }
        }

        *self = candidate;
        Ok(())
    }

    /// Returns the accumulated bounds, or None if no value contributed.
    pub const fn finish(self) -> Option<PriceRangeBounds> {
        self.bounds
    }

    /// Clears all accumulated extrema.
    pub fn clear(&mut self) {
        self.bounds = None;
    }

    /// Returns whether no value has contributed to the accumulator.
    pub const fn is_empty(&self) -> bool {
        self.bounds.is_none()
    }
}
