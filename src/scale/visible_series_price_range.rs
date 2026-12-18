use crate::{
    data::{LogicalIndex, Observation, SeriesBuffer, SeriesIndexMap},
    values::PriceValue,
};

use super::{
    PriceRangeAccumulator, PriceScaleError, PriceScalePixelMargins, PriceScaleSourceRange,
    VisibleLogicalRange,
};

const MAX_PRECISE_LOGICAL_INDEX: f64 = 4_503_599_627_370_495.0;

/// Resolves one series' visible raw-price range and relative-price reference.
pub struct VisibleSeriesPriceRange;

impl VisibleSeriesPriceRange {
    /// Builds a source contribution from a series and its shared-domain index map.
    ///
    /// The visible interval follows strict-range semantics: floor the left
    /// endpoint and ceil the right endpoint, both inclusive. The reference
    /// value is the first non-whitespace observation at or after the strict
    /// left endpoint, even when that observation is to the right of the
    /// visible interval. Returns None when no reference or visible prices
    /// exist. Invisible-series filtering remains the caller's responsibility.
    /// The supplied index map must be rebuilt after every series or domain update,
    /// including updates that leave the observation count unchanged.
    pub fn calculate<T: PriceValue>(
        series: &SeriesBuffer<T>,
        index_map: &SeriesIndexMap,
        visible: VisibleLogicalRange,
        margins: PriceScalePixelMargins,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError> {
        Self::calculate_observations(series.observations(), index_map, visible, margins)
    }

    /// Calculates a visible contribution from an immutable observation snapshot.
    pub fn calculate_observations<T: PriceValue>(
        observations: &[Observation<T>],
        index_map: &SeriesIndexMap,
        visible: VisibleLogicalRange,
        margins: PriceScalePixelMargins,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError> {
        if index_map.observation_count() != observations.len() {
            return Err(PriceScaleError::SeriesIndexMapMismatch);
        }

        let from = checked_logical_index(visible.from().get().floor())?;
        let to = checked_logical_index(visible.to().get().ceil())?;

        let Some(first_observation) = index_map.first_observation_at_or_after(from) else {
            return Ok(None);
        };
        let Some(base_value) = observations[first_observation..]
            .iter()
            .find_map(|observation| observation.value_ref().map(PriceValue::reference_value))
        else {
            return Ok(None);
        };
        if !base_value.is_finite() {
            return Err(PriceScaleError::NonFinitePrice);
        }

        let visible_observations = index_map
            .observation_range(from, to)
            .ok_or(PriceScaleError::InvalidObservationRange)?;
        let mut accumulator = PriceRangeAccumulator::default();
        accumulator.include_observations(observations, visible_observations)?;

        let Some(bounds) = accumulator.finish() else {
            return Ok(None);
        };

        Ok(Some(PriceScaleSourceRange::new(
            bounds,
            Some(base_value),
            margins,
        )))
    }
}

fn checked_logical_index(value: f64) -> Result<LogicalIndex, PriceScaleError> {
    if !value.is_finite()
        || !(-MAX_PRECISE_LOGICAL_INDEX..=MAX_PRECISE_LOGICAL_INDEX).contains(&value)
    {
        return Err(PriceScaleError::VisibleLogicalRangeOutOfBounds);
    }

    Ok(LogicalIndex::new(value as i64))
}
