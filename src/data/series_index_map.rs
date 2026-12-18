use core::ops::Range;

use crate::{
    data::{DataError, SeriesBuffer},
    values::ChartValue,
};

use super::{LogicalIndex, SharedTimeDomain};

/// Immutable lookup snapshot between one series and a shared chart time domain.
///
/// The forward mapping resolves a series-local observation position to the
/// shared logical coordinate. The reverse mapping resolves a shared coordinate
/// to an observation position, or `None` when this series has no observation
/// at that time. Whitespace observations are present in both mappings.
///
/// Rebuild this map after either the series observations or shared domain
/// changes. Logical indices are positional and can shift after historical
/// insertions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeriesIndexMap {
    observation_to_logical: Vec<LogicalIndex>,
    logical_to_observation: Vec<Option<usize>>,
}

impl SeriesIndexMap {
    /// Builds both lookup directions from a validated series and shared domain.
    pub fn new<T: ChartValue>(
        series: &SeriesBuffer<T>,
        shared_domain: &SharedTimeDomain,
    ) -> Result<Self, DataError> {
        if let (Some(series_domain), Some(shared_time_domain)) =
            (series.domain(), shared_domain.domain())
        {
            if series_domain != shared_time_domain {
                return Err(DataError::MixedTimeDomains);
            }
        }

        Self::new_from_observations(series.observations(), shared_domain)
    }

    /// Builds a mapping from a validated ordered view without copying its observations.
    pub(crate) fn new_from_observations<T: ChartValue>(
        observations: &[crate::data::Observation<T>],
        shared_domain: &SharedTimeDomain,
    ) -> Result<Self, DataError> {
        let mut observation_to_logical = Vec::with_capacity(observations.len());
        let mut logical_to_observation = vec![None; shared_domain.len()];
        let mut shared_points = shared_domain.iter().peekable();

        // Both inputs are strictly ordered, so a merge walk builds the maps
        // in O(n + m) rather than performing one binary search per observation.
        for (observation_index, observation) in observations.iter().enumerate() {
            let logical_index = loop {
                let Some((logical_index, shared_time)) = shared_points.peek().copied() else {
                    return Err(DataError::ObservationTimeNotInSharedDomain);
                };

                match shared_time
                    .cmp_same_domain(observation.time())
                    .ok_or(DataError::MixedTimeDomains)?
                {
                    core::cmp::Ordering::Less => {
                        shared_points.next();
                    }
                    core::cmp::Ordering::Equal => {
                        shared_points.next();
                        break logical_index;
                    }
                    core::cmp::Ordering::Greater => {
                        return Err(DataError::ObservationTimeNotInSharedDomain);
                    }
                }
            };

            let shared_index = usize::try_from(logical_index.get())
                .map_err(|_| DataError::ObservationTimeNotInSharedDomain)?;
            logical_to_observation[shared_index] = Some(observation_index);
            observation_to_logical.push(logical_index);
        }

        Ok(Self {
            observation_to_logical,
            logical_to_observation,
        })
    }

    /// Builds a mapping for a series with one not-yet-published historical insertion.
    pub(crate) fn new_with_inserted_time<T: ChartValue>(
        observations: &[crate::data::Observation<T>],
        insertion_index: usize,
        inserted_time: crate::time::TimePoint,
        shared_domain: &SharedTimeDomain,
    ) -> Result<Self, DataError> {
        if insertion_index > observations.len() {
            return Err(DataError::ObservationTimeNotInSharedDomain);
        }

        let mut observation_to_logical = Vec::with_capacity(observations.len() + 1);
        let mut logical_to_observation = vec![None; shared_domain.len()];
        let mut shared_points = shared_domain.iter().peekable();

        for observation_index in 0..=observations.len() {
            let time = if observation_index == insertion_index {
                inserted_time
            } else {
                let source_index = observation_index
                    .checked_sub(usize::from(observation_index > insertion_index))
                    .ok_or(DataError::ObservationTimeNotInSharedDomain)?;
                observations
                    .get(source_index)
                    .ok_or(DataError::ObservationTimeNotInSharedDomain)?
                    .time()
            };

            let logical_index = loop {
                let Some((logical_index, shared_time)) = shared_points.peek().copied() else {
                    return Err(DataError::ObservationTimeNotInSharedDomain);
                };
                match shared_time
                    .cmp_same_domain(time)
                    .ok_or(DataError::MixedTimeDomains)?
                {
                    core::cmp::Ordering::Less => {
                        shared_points.next();
                    }
                    core::cmp::Ordering::Equal => {
                        shared_points.next();
                        break logical_index;
                    }
                    core::cmp::Ordering::Greater => {
                        return Err(DataError::ObservationTimeNotInSharedDomain);
                    }
                }
            };

            let shared_index = usize::try_from(logical_index.get())
                .map_err(|_| DataError::ObservationTimeNotInSharedDomain)?;
            logical_to_observation[shared_index] = Some(observation_index);
            observation_to_logical.push(logical_index);
        }

        Ok(Self {
            observation_to_logical,
            logical_to_observation,
        })
    }

    /// Resolves a series-local observation position to its shared logical index.
    pub fn logical_index_for_observation(&self, observation_index: usize) -> Option<LogicalIndex> {
        self.observation_to_logical.get(observation_index).copied()
    }

    /// Resolves a shared logical index to this series' observation position.
    ///
    /// Returns `None` for out-of-range coordinates and for times where this
    /// series has no observation.
    pub fn observation_index_at(&self, logical_index: LogicalIndex) -> Option<usize> {
        usize::try_from(logical_index.get())
            .ok()
            .and_then(|index| self.logical_to_observation.get(index).copied())
            .flatten()
    }

    /// Returns the first series observation at or after a shared logical index.
    ///
    /// Whitespace observations are included because they occupy real time
    /// coordinates. Callers looking for a plotted value must skip them.
    pub fn first_observation_at_or_after(&self, logical_index: LogicalIndex) -> Option<usize> {
        let index = self.lower_bound(logical_index);
        (index < self.observation_to_logical.len()).then_some(index)
    }

    /// Resolves an inclusive logical interval to a half-open observation range.
    ///
    /// The returned range includes every observation whose shared logical
    /// index is between from and to, inclusive. Reversed intervals return
    /// None; an interval with no observations returns an empty range.
    pub fn observation_range(&self, from: LogicalIndex, to: LogicalIndex) -> Option<Range<usize>> {
        if from > to {
            return None;
        }

        Some(self.lower_bound(from)..self.upper_bound(to))
    }

    /// Number of observations represented by this mapping.
    pub fn observation_count(&self) -> usize {
        self.observation_to_logical.len()
    }

    /// Number of coordinates in the shared domain used to build this mapping.
    pub fn shared_domain_len(&self) -> usize {
        self.logical_to_observation.len()
    }

    /// Returns whether the series has no observations.
    pub fn is_empty(&self) -> bool {
        self.observation_to_logical.is_empty()
    }

    /// Iterates over series-local positions and their shared logical indices.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (usize, LogicalIndex)> + '_ {
        self.observation_to_logical.iter().copied().enumerate()
    }

    /// Appends one new coordinate at the tail of the shared domain.
    ///
    /// The supplied index must equal the current shared-domain length. This
    /// keeps the mapping append-only; historical insertions require rebuilding
    /// the map because they shift existing logical indices.
    pub fn try_append_shared_coordinate(
        &mut self,
        logical_index: LogicalIndex,
    ) -> Result<(), DataError> {
        let expected = i64::try_from(self.logical_to_observation.len())
            .map_err(|_| DataError::InvalidSeriesIndexMapAppend)?;
        if logical_index.get() != expected {
            return Err(DataError::InvalidSeriesIndexMapAppend);
        }
        self.logical_to_observation.push(None);
        Ok(())
    }

    /// Appends one series observation at an existing, previously unmapped
    /// shared coordinate.
    ///
    /// Observation positions must be contiguous, and logical coordinates must
    /// be strictly later than the series' previous observation. A coordinate
    /// may be appended to the shared domain without an observation for this
    /// series; another series can therefore map it later.
    pub fn try_append_observation(
        &mut self,
        logical_index: LogicalIndex,
        observation_index: usize,
    ) -> Result<(), DataError> {
        if observation_index != self.observation_to_logical.len()
            || self
                .observation_to_logical
                .last()
                .is_some_and(|previous| *previous >= logical_index)
        {
            return Err(DataError::InvalidSeriesIndexMapAppend);
        }
        let shared_index = usize::try_from(logical_index.get())
            .map_err(|_| DataError::InvalidSeriesIndexMapAppend)?;
        let Some(slot) = self.logical_to_observation.get_mut(shared_index) else {
            return Err(DataError::InvalidSeriesIndexMapAppend);
        };
        if slot.is_some() {
            return Err(DataError::InvalidSeriesIndexMapAppend);
        }
        *slot = Some(observation_index);
        self.observation_to_logical.push(logical_index);
        Ok(())
    }

    // Internal fast path used by ChartDataLayer after it has validated the
    // complete multi-series append transaction.
    pub(crate) fn append_shared_coordinate(&mut self) {
        self.logical_to_observation.push(None);
    }

    pub(crate) fn can_append_observation(
        &self,
        logical_index: LogicalIndex,
        observation_index: usize,
        coordinate_is_new: bool,
    ) -> bool {
        if observation_index != self.observation_to_logical.len() {
            return false;
        }
        let Ok(shared_index) = usize::try_from(logical_index.get()) else {
            return false;
        };
        let Some(expected_len) = self
            .logical_to_observation
            .len()
            .checked_add(usize::from(coordinate_is_new))
        else {
            return false;
        };
        if shared_index >= expected_len {
            return false;
        }
        if coordinate_is_new {
            shared_index == self.logical_to_observation.len()
        } else {
            self.logical_to_observation
                .get(shared_index)
                .is_some_and(Option::is_none)
        }
    }

    pub(crate) fn append_observation(
        &mut self,
        logical_index: LogicalIndex,
        observation_index: usize,
    ) -> bool {
        if observation_index != self.observation_to_logical.len() {
            return false;
        }
        let Ok(shared_index) = usize::try_from(logical_index.get()) else {
            return false;
        };
        let Some(slot) = self.logical_to_observation.get_mut(shared_index) else {
            return false;
        };
        if slot.is_some() {
            return false;
        }
        *slot = Some(observation_index);
        self.observation_to_logical.push(logical_index);
        true
    }

    fn lower_bound(&self, logical_index: LogicalIndex) -> usize {
        self.observation_to_logical
            .partition_point(|existing| *existing < logical_index)
    }

    fn upper_bound(&self, logical_index: LogicalIndex) -> usize {
        self.observation_to_logical
            .partition_point(|existing| *existing <= logical_index)
    }
}
