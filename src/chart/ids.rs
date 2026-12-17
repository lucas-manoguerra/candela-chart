use super::ChartError;
use core::sync::atomic::{AtomicU64, Ordering};

static NEXT_CHART_ID: AtomicU64 = AtomicU64::new(1);

/// Stable identity for one chart instance.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ChartId(u64);

impl ChartId {
    pub(crate) fn allocate() -> Result<Self, ChartError> {
        let mut current = NEXT_CHART_ID.load(Ordering::Relaxed);

        loop {
            let next = current.checked_add(1).ok_or(ChartError::ChartIdExhausted)?;

            match NEXT_CHART_ID.compare_exchange_weak(
                current,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Ok(Self(current)),
                Err(actual) => current = actual,
            }
        }
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Stable identity for a series within its owning chart.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SeriesId(u64);

impl SeriesId {
    pub(crate) const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A series reference carrying its chart ownership boundary.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SeriesHandle {
    chart_id: ChartId,
    series_id: SeriesId,
}

impl SeriesHandle {
    pub(crate) const fn new(chart_id: ChartId, series_id: SeriesId) -> Self {
        Self {
            chart_id,
            series_id,
        }
    }

    pub const fn chart_id(self) -> ChartId {
        self.chart_id
    }

    pub const fn series_id(self) -> SeriesId {
        self.series_id
    }
}
