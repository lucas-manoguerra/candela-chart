use crate::{
    data::{Observation, SeriesBuffer, SeriesIndexMap},
    values::{ChartValue, PriceValue},
};

use super::{
    PriceScaleError, PriceScalePixelMargins, PriceScaleSourceRange, VisibleLogicalRange,
    VisibleSeriesPriceRange,
};

/// A visible data source that can contribute raw bounds to a shared price scale.
///
/// Implementations may wrap a SeriesBuffer or provide custom autoscale bounds.
/// Visibility is checked before requesting a source range.
pub trait PriceScaleAutoRangeSource {
    /// Returns whether this source participates in autoscaling.
    fn is_visible(&self) -> bool;

    /// Validates this source against the shared time-domain length.
    ///
    /// Custom sources without an index-map snapshot can keep the default.
    fn validate_time_domain(&self, _logical_count: usize) -> Result<(), PriceScaleError> {
        Ok(())
    }

    /// Resolves this source's raw bounds for the current visible logical range.
    fn visible_price_range(
        &self,
        visible: VisibleLogicalRange,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError>;
}

/// Adapter that resolves a typed series through its shared-domain index map.
///
/// The map must be rebuilt after every series or domain mutation, including
/// same-length replacements. The coordinator detects domain-length mismatches,
/// but the current snapshot contract cannot identify different equal-length domains.
pub struct SeriesPriceScaleSource<'a, T> {
    observations: &'a [Observation<T>],
    index_map: &'a SeriesIndexMap,
    margins: PriceScalePixelMargins,
    visible: bool,
}

impl<'a, T: ChartValue> SeriesPriceScaleSource<'a, T> {
    /// Creates a visible series source with explicit pixel margins.
    pub const fn new(
        series: &'a SeriesBuffer<T>,
        index_map: &'a SeriesIndexMap,
        margins: PriceScalePixelMargins,
    ) -> Self {
        Self {
            observations: series.observations(),
            index_map,
            margins,
            visible: true,
        }
    }

    /// Creates a source from an immutable observation snapshot.
    pub const fn from_observations(
        observations: &'a [Observation<T>],
        index_map: &'a SeriesIndexMap,
        margins: PriceScalePixelMargins,
    ) -> Self {
        Self {
            observations,
            index_map,
            margins,
            visible: true,
        }
    }

    /// Sets whether the series participates in shared autoscaling.
    pub const fn with_visibility(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl<T: PriceValue> PriceScaleAutoRangeSource for SeriesPriceScaleSource<'_, T> {
    fn is_visible(&self) -> bool {
        self.visible
    }

    fn validate_time_domain(&self, logical_count: usize) -> Result<(), PriceScaleError> {
        if self.index_map.shared_domain_len() == logical_count {
            Ok(())
        } else {
            Err(PriceScaleError::SeriesIndexMapDomainMismatch)
        }
    }

    fn visible_price_range(
        &self,
        visible: VisibleLogicalRange,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError> {
        VisibleSeriesPriceRange::calculate_observations(
            self.observations,
            self.index_map,
            visible,
            self.margins,
        )
    }
}
