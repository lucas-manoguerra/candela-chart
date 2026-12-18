use thiserror::Error;

use super::{
    PriceScaleAutoRange, PriceScaleAutoRangeResult, PriceScaleAutoRangeSource, PriceScaleError,
    PriceScaleMode, PriceScalePixelMargins, PriceScaleSourceRange, TimeScale, TimeScaleError,
};

/// Errors raised while resolving visible sources and coordinating autoscaling.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceScaleAutoRangeCoordinatorError {
    #[error(transparent)]
    TimeScale(#[from] TimeScaleError),
    #[error(transparent)]
    PriceScale(#[from] PriceScaleError),
}

/// Describes how the coordinator selected the current price range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PriceScaleAutoRangeStatus {
    /// At least one visible source contributed and a new range was calculated.
    Recalculated,
    /// No source contributed; the current range was kept.
    Retained,
    /// No source contributed and no compatible range existed, so the default was initialized.
    Initialized,
}

/// Current range and the action taken during one autoscale pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleAutoRangeUpdate {
    result: PriceScaleAutoRangeResult,
    status: PriceScaleAutoRangeStatus,
}

impl PriceScaleAutoRangeUpdate {
    pub const fn result(self) -> PriceScaleAutoRangeResult {
        self.result
    }

    pub const fn status(self) -> PriceScaleAutoRangeStatus {
        self.status
    }
}

/// Coordinates visible series contributions and retains empty-range state.
///
/// One coordinator instance represents one shared price scale. The scratch
/// vector is reused between calculations to avoid allocating a new contribution
/// list on every viewport update. This type owns no series data;
/// callers own source lifetimes and rebuild their index maps after data/domain
/// mutations.
#[derive(Debug, Default)]
pub struct PriceScaleAutoRangeCoordinator {
    current: Option<PriceScaleAutoRangeResult>,
    source_ranges: Vec<PriceScaleSourceRange>,
}

impl PriceScaleAutoRangeCoordinator {
    /// Creates an empty coordinator.
    pub const fn new() -> Self {
        Self {
            current: None,
            source_ranges: Vec::new(),
        }
    }

    /// Recalculates one shared range from all visible sources in the time scale.
    ///
    /// Sources are queried only when visible. If the time domain is empty, or
    /// no visible source has both a first reference and visible price bounds,
    /// the previous compatible result is retained. A first calculation (or
    /// mode change) initializes the upstream-compatible default range [-0.5, 0.5].
    pub fn recalculate(
        &mut self,
        time_scale: &TimeScale<'_>,
        sources: &[&dyn PriceScaleAutoRangeSource],
        mode: PriceScaleMode,
        min_move: f64,
        edge_mark_padding: f64,
    ) -> Result<PriceScaleAutoRangeUpdate, PriceScaleAutoRangeCoordinatorError> {
        self.source_ranges.clear();
        PriceScaleAutoRange::validate_options(min_move, edge_mark_padding)?;
        let empty_source_margins =
            PriceScalePixelMargins::new(edge_mark_padding, edge_mark_padding)?;

        if let Some(visible) = time_scale.visible_logical_range()? {
            for source in sources {
                if !source.is_visible() {
                    continue;
                }

                if let Err(error) = source.validate_time_domain(time_scale.len()) {
                    self.source_ranges.clear();
                    return Err(error.into());
                }

                let range = match source.visible_price_range(visible) {
                    Ok(range) => range,
                    Err(error) => {
                        self.source_ranges.clear();
                        return Err(error.into());
                    }
                };
                if let Some(range) = range {
                    self.source_ranges.push(range);
                }
            }
        }

        let calculated = match PriceScaleAutoRange::calculate(
            mode,
            &self.source_ranges,
            min_move,
            edge_mark_padding,
        ) {
            Ok(calculated) => calculated,
            Err(error) => {
                self.source_ranges.clear();
                return Err(error.into());
            }
        };

        let (result, status) = match calculated {
            Some(result) => (result, PriceScaleAutoRangeStatus::Recalculated),
            None => match self.current.filter(|current| current.mode() == mode) {
                Some(current) => (
                    current.with_source_margins(empty_source_margins),
                    PriceScaleAutoRangeStatus::Retained,
                ),
                None => (
                    PriceScaleAutoRangeResult::default_for_mode(mode)?
                        .with_source_margins(empty_source_margins),
                    PriceScaleAutoRangeStatus::Initialized,
                ),
            },
        };

        self.current = Some(result);
        Ok(PriceScaleAutoRangeUpdate { result, status })
    }

    /// Returns the most recently selected range, if the coordinator was used.
    pub const fn current(&self) -> Option<PriceScaleAutoRangeResult> {
        self.current
    }

    /// Clears the retained range while preserving scratch-vector capacity.
    pub fn reset(&mut self) {
        self.current = None;
        self.source_ranges.clear();
    }

    /// Number of visible source contributions in the most recent successful calculation.
    pub fn source_count(&self) -> usize {
        self.source_ranges.len()
    }
}
