use crate::{
    data::{LogicalIndex, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    values::ChartValue,
};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrosshairPosition {
    logical_index: LogicalIndex,
    time: crate::time::TimePoint,
    shared_domain_len: usize,
}

impl CrosshairPosition {
    /// Resolves a discrete logical coordinate into its exact shared time point.
    ///
    /// Pixel-to-logical conversion belongs to the time-scale interaction layer.
    /// This type represents the already-resolved horizontal anchor.
    pub fn at(logical_index: LogicalIndex, domain: &SharedTimeDomain) -> Option<Self> {
        let time = domain.time_at(logical_index)?;
        Some(Self {
            logical_index,
            time,
            shared_domain_len: domain.len(),
        })
    }

    pub const fn logical_index(self) -> LogicalIndex {
        self.logical_index
    }

    pub const fn time(self) -> crate::time::TimePoint {
        self.time
    }
}

/// Data available from one series at a crosshair's exact logical coordinate.
///
/// Whitespace is distinct from a missing observation. It occupies a real
/// coordinate in the series but has no plottable value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SeriesCrosshairData<'a, T> {
    Missing,
    Whitespace {
        observation_index: usize,
        observation: &'a Observation<T>,
    },
    Value {
        observation_index: usize,
        observation: &'a Observation<T>,
        value: &'a T,
    },
}

impl<'a, T> SeriesCrosshairData<'a, T> {
    pub const fn observation(&self) -> Option<&'a Observation<T>> {
        match self {
            Self::Missing => None,
            Self::Whitespace { observation, .. } | Self::Value { observation, .. } => {
                Some(*observation)
            }
        }
    }
}

/// Failures caused by using incompatible or stale crosshair lookup snapshots.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum CrosshairError {
    #[error("series index map was built for a different shared time-domain length")]
    SharedDomainMismatch,
    #[error("series index map is stale for the supplied series observations")]
    StaleSeriesIndexMap,
}

/// Resolves one series at the crosshair's exact logical coordinate.
///
/// No nearest-point fallback or interpolation is performed. Rebuild the
/// SeriesIndexMap whenever its series or shared domain changes.
pub fn resolve_series_data<'a, T: ChartValue>(
    position: CrosshairPosition,
    series: &'a SeriesBuffer<T>,
    index_map: &'a SeriesIndexMap,
) -> Result<SeriesCrosshairData<'a, T>, CrosshairError> {
    if index_map.shared_domain_len() != position.shared_domain_len {
        return Err(CrosshairError::SharedDomainMismatch);
    }

    if index_map.observation_count() != series.len() {
        return Err(CrosshairError::StaleSeriesIndexMap);
    }

    let Some(observation_index) = index_map.observation_index_at(position.logical_index) else {
        return Ok(SeriesCrosshairData::Missing);
    };

    let observation = series
        .observations()
        .get(observation_index)
        .ok_or(CrosshairError::StaleSeriesIndexMap)?;

    if observation.time() != position.time {
        return Err(CrosshairError::StaleSeriesIndexMap);
    }

    match observation.value_ref() {
        Some(value) => Ok(SeriesCrosshairData::Value {
            observation_index,
            observation,
            value,
        }),
        None => Ok(SeriesCrosshairData::Whitespace {
            observation_index,
            observation,
        }),
    }
}
