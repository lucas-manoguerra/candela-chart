use core::cmp::Ordering;

use crate::{
    data::{DataError, Observation},
    time::{TimeDomain, TimePoint},
    values::ChartValue,
};

/// Result of applying one observation to a series.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpdateOutcome {
    Appended,
    ReplacedLatest,
    InsertedHistorical,
    ReplacedHistorical,
}

/// Ordered storage for one series' observations.
///
/// The initial implementation uses a contiguous vector. Appends are amortized
/// O(1); historical insertion is O(n) and intended for corrections, not feeds
/// that continuously deliver out-of-order events.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesBuffer<T> {
    domain: Option<TimeDomain>,
    observations: Vec<Observation<T>>,
}

impl<T: ChartValue> Default for SeriesBuffer<T> {
    fn default() -> Self {
        Self {
            domain: None,
            observations: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UpdatePlan {
    Append { initialize_domain: bool },
    ReplaceLatest { index: usize },
}

impl UpdatePlan {
    pub(crate) const fn outcome(self) -> UpdateOutcome {
        match self {
            Self::Append { .. } => UpdateOutcome::Appended,
            Self::ReplaceLatest { .. } => UpdateOutcome::ReplacedLatest,
        }
    }
}

impl<T: ChartValue> SeriesBuffer<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.observations.len()
    }
    pub fn is_empty(&self) -> bool {
        self.observations.is_empty()
    }
    pub fn domain(&self) -> Option<TimeDomain> {
        self.domain
    }
    pub fn observations(&self) -> &[Observation<T>] {
        &self.observations
    }
    pub fn latest(&self) -> Option<&Observation<T>> {
        self.observations.last()
    }

    /// Replaces the complete dataset after validating it transactionally.
    pub fn replace_all(&mut self, observations: Vec<Observation<T>>) -> Result<(), DataError> {
        let mut domain = None;
        let mut previous: Option<TimePoint> = None;

        for observation in &observations {
            validate_observation(observation)?;
            validate_domain(&mut domain, observation.time())?;

            if previous.is_some_and(|time| {
                matches!(
                    time.cmp_same_domain(observation.time()),
                    Some(Ordering::Greater | Ordering::Equal)
                )
            }) {
                return Err(DataError::NonIncreasingTime);
            }
            previous = Some(observation.time());
        }

        self.domain = domain;
        self.observations = observations;
        Ok(())
    }

    /// Validates an incremental update without changing the buffer.
    ///
    /// The returned plan is valid only while this buffer remains unchanged.
    pub(crate) fn preview_update(
        &self,
        observation: &Observation<T>,
    ) -> Result<UpdatePlan, DataError> {
        validate_observation(observation)?;
        self.validate_time_domain(observation.time())?;

        let Some(latest_time) = self.observations.last().map(Observation::time) else {
            return Ok(UpdatePlan::Append {
                initialize_domain: true,
            });
        };

        match observation
            .time()
            .cmp_same_domain(latest_time)
            .ok_or(DataError::MixedTimeDomains)?
        {
            Ordering::Greater => Ok(UpdatePlan::Append {
                initialize_domain: false,
            }),
            Ordering::Equal => Ok(UpdatePlan::ReplaceLatest {
                index: self.observations.len() - 1,
            }),
            Ordering::Less => Err(DataError::OutOfOrder),
        }
    }

    /// Applies a previously validated plan without introducing a fallible path.
    ///
    /// Callers must not mutate this buffer between preview_update and this
    /// method. The chart data layer coordinates its shared domain and indexes
    /// before applying the observation.
    pub(crate) fn apply_update(
        &mut self,
        observation: Observation<T>,
        plan: UpdatePlan,
    ) -> UpdateOutcome {
        match plan {
            UpdatePlan::Append { initialize_domain } => {
                if initialize_domain {
                    self.domain = Some(observation.time().domain());
                }
                self.observations.push(observation);
            }
            UpdatePlan::ReplaceLatest { index } => {
                debug_assert_eq!(index + 1, self.observations.len());
                self.observations[index] = observation;
            }
        }
        plan.outcome()
    }

    /// Appends a newer observation or replaces the latest observation.
    /// Older observations must use update_historical.
    pub fn update(&mut self, observation: Observation<T>) -> Result<UpdateOutcome, DataError> {
        let plan = self.preview_update(&observation)?;
        Ok(self.apply_update(observation, plan))
    }

    /// Inserts or replaces an observation at any time while preserving order.
    /// This operation may shift the vector and is not intended for hot paths.
    pub fn update_historical(
        &mut self,
        observation: Observation<T>,
    ) -> Result<UpdateOutcome, DataError> {
        validate_observation(&observation)?;
        self.validate_time_domain(observation.time())?;

        let target = observation.time();
        let mut low = 0;
        let mut high = self.observations.len();

        while low < high {
            let middle = low + (high - low) / 2;
            let ordering = self.observations[middle]
                .time()
                .cmp_same_domain(target)
                .ok_or(DataError::MixedTimeDomains)?;

            match ordering {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => {
                    self.observations[middle] = observation;
                    return if middle + 1 == self.observations.len() {
                        Ok(UpdateOutcome::ReplacedLatest)
                    } else {
                        Ok(UpdateOutcome::ReplacedHistorical)
                    };
                }
            }
        }

        let domain = target.domain();
        self.observations.insert(low, observation);
        self.domain.get_or_insert(domain);
        Ok(UpdateOutcome::InsertedHistorical)
    }

    /// Removes exactly `count` tail observations, preserving state on invalid counts.
    pub fn pop(&mut self, count: usize) -> Result<Vec<Observation<T>>, DataError> {
        if count > self.observations.len() {
            return Err(DataError::PopCountExceedsSeriesLength);
        }
        let retained_len = self.observations.len() - count;
        let removed = self.observations.split_off(retained_len);
        if self.observations.is_empty() {
            self.domain = None;
        }
        Ok(removed)
    }

    pub fn clear(&mut self) {
        self.observations.clear();
        self.domain = None;
    }

    fn validate_time_domain(&self, time: TimePoint) -> Result<(), DataError> {
        if self.domain.is_some_and(|domain| domain != time.domain()) {
            Err(DataError::MixedTimeDomains)
        } else {
            Ok(())
        }
    }
}

fn validate_observation<T: ChartValue>(observation: &Observation<T>) -> Result<(), DataError> {
    if let Some(value) = observation.value_ref() {
        value.validate()?;
    }
    Ok(())
}

fn validate_domain(domain: &mut Option<TimeDomain>, time: TimePoint) -> Result<(), DataError> {
    match domain {
        Some(existing) if *existing != time.domain() => Err(DataError::MixedTimeDomains),
        Some(_) => Ok(()),
        None => {
            *domain = Some(time.domain());
            Ok(())
        }
    }
}
