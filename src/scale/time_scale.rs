use thiserror::Error;

use crate::{
    data::{LogicalIndex, SharedTimeDomain},
    scale::{
        HorizontalViewport, LogicalCoordinate, ScaleError, ScreenCoordinate, ViewportError,
        VisibleLogicalRange,
    },
    time::TimePoint,
};

/// A time range whose endpoints are present in the shared chart domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimePointRange {
    from: TimePoint,
    to: TimePoint,
}

impl TimePointRange {
    pub const fn from(self) -> TimePoint {
        self.from
    }

    /// Returns the inclusive ending time point.
    pub const fn to(self) -> TimePoint {
        self.to
    }
}

/// Errors raised while composing a shared time domain with a horizontal viewport.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeScaleError {
    #[error(
        "viewport base index {viewport_base_index} does not match shared-domain last index {domain_last_index}"
    )]
    DomainViewportMismatch {
        domain_last_index: i64,
        viewport_base_index: i64,
    },
    #[error("logical coordinate is outside the precise index range supported by f64")]
    LogicalIndexOutOfRange,
    #[error(transparent)]
    Scale(#[from] ScaleError),
    #[error(transparent)]
    Viewport(#[from] ViewportError),
}

/// Read-only time-axis mapping over a shared time domain and horizontal viewport.
///
/// The scale borrows both inputs so mappings always use a consistent pair of
/// data and viewport state. Mutate either input only after the scale view is
/// no longer in use, then construct a new view.
#[derive(Clone, Copy, Debug)]
pub struct TimeScale<'a> {
    domain: &'a SharedTimeDomain,
    viewport: &'a HorizontalViewport,
}

impl<'a> TimeScale<'a> {
    /// Creates a time-scale view and validates the domain/viewport base index.
    ///
    /// Empty domains are supported and return None from data-dependent
    /// conversions. A non-empty domain must end at the viewport's base index.
    pub fn new(
        domain: &'a SharedTimeDomain,
        viewport: &'a HorizontalViewport,
    ) -> Result<Self, TimeScaleError> {
        if let Some(last_index) = domain.last_index() {
            if last_index != viewport.base_index() {
                return Err(TimeScaleError::DomainViewportMismatch {
                    domain_last_index: last_index.get(),
                    viewport_base_index: viewport.base_index().get(),
                });
            }
        }

        Ok(Self { domain, viewport })
    }

    /// Returns whether the shared time domain is empty.
    pub fn is_empty(&self) -> bool {
        self.domain.is_empty()
    }

    /// Returns the number of time points in the shared domain.
    pub fn len(&self) -> usize {
        self.domain.len()
    }

    /// Returns the exact time coordinate stored at index.
    pub fn index_to_time(&self, index: LogicalIndex) -> Option<TimePoint> {
        self.domain.time_at(index)
    }

    /// Maps a time to an index.
    ///
    /// When find_nearest is true, an in-between time maps to the next newer
    /// point and a time after the domain maps to the latest point, matching
    /// Lightweight Charts v5.3.0 lower-bound semantics.
    pub fn time_to_index(&self, time: TimePoint, find_nearest: bool) -> Option<LogicalIndex> {
        if self.domain.domain() != Some(time.domain()) {
            return None;
        }

        let index = match self.domain.index_at_or_after(time) {
            Some(index) => index,
            None if find_nearest => self.domain.last_index()?,
            None => return None,
        };

        if self.domain.time_at(index) == Some(time) || find_nearest {
            Some(index)
        } else {
            None
        }
    }

    /// Maps a logical index to its bar-center coordinate.
    ///
    /// Indices outside the loaded data range are still transformable while
    /// the domain is non-empty, allowing callers to position annotations.
    pub fn index_to_coordinate(
        &self,
        index: LogicalIndex,
    ) -> Result<Option<ScreenCoordinate>, TimeScaleError> {
        if self.is_empty() {
            return Ok(None);
        }

        let logical = LogicalCoordinate::from_index(index)?;
        self.logical_to_coordinate(logical)
    }

    /// Maps a continuous logical coordinate to plot-local pixels.
    pub fn logical_to_coordinate(
        &self,
        logical: LogicalCoordinate,
    ) -> Result<Option<ScreenCoordinate>, TimeScaleError> {
        if self.is_empty() {
            return Ok(None);
        }

        Ok(Some(self.viewport.transform().logical_to_screen(logical)?))
    }

    /// Maps plot-local pixels to a continuous logical coordinate.
    pub fn coordinate_to_logical_coordinate(
        &self,
        coordinate: ScreenCoordinate,
    ) -> Result<Option<LogicalCoordinate>, TimeScaleError> {
        if self.is_empty() {
            return Ok(None);
        }

        Ok(Some(
            self.viewport.transform().screen_to_logical(coordinate)?,
        ))
    }

    /// Maps a coordinate to the logical index occupying that bar slot.
    ///
    /// The center-based coordinate is shifted by half a bar, rounded to six
    /// decimal places, and ceiled to match the upstream coordinate-to-index convention.
    pub fn coordinate_to_logical(
        &self,
        coordinate: ScreenCoordinate,
    ) -> Result<Option<LogicalIndex>, TimeScaleError> {
        let Some(logical) = self.coordinate_to_logical_coordinate(coordinate)? else {
            return Ok(None);
        };

        let scaled = (logical.get() - 0.5) * 1_000_000.0;
        if !scaled.is_finite() {
            return Err(TimeScaleError::LogicalIndexOutOfRange);
        }

        // floor(x + 0.5) reproduces JavaScript Math.round tie behavior.
        let rounded = (scaled + 0.5).floor() / 1_000_000.0;
        Ok(Some(checked_logical_index(rounded.ceil())?))
    }

    /// Maps an exact time point to its bar-center coordinate.
    ///
    /// Missing times return None; this method never performs nearest lookup.
    pub fn time_to_coordinate(
        &self,
        time: TimePoint,
    ) -> Result<Option<ScreenCoordinate>, TimeScaleError> {
        let Some(index) = self.time_to_index(time, false) else {
            return Ok(None);
        };

        self.index_to_coordinate(index)
    }

    /// Maps a plot coordinate to the time point occupying its bar slot.
    pub fn coordinate_to_time(
        &self,
        coordinate: ScreenCoordinate,
    ) -> Result<Option<TimePoint>, TimeScaleError> {
        let Some(index) = self.coordinate_to_logical(coordinate)? else {
            return Ok(None);
        };

        Ok(self.domain.time_at(index))
    }

    /// Returns the fractional logical interval visible in the viewport.
    pub fn visible_logical_range(&self) -> Result<Option<VisibleLogicalRange>, TimeScaleError> {
        if self.is_empty() {
            return Ok(None);
        }

        Ok(Some(self.viewport.visible_range()?))
    }

    /// Returns the visible time endpoints using floor/ceil strict-range rules.
    ///
    /// The resulting indices are clamped to the loaded domain. A viewport
    /// wholly outside the domain has no visible time range.
    pub fn visible_time_range(&self) -> Result<Option<TimePointRange>, TimeScaleError> {
        let Some(range) = self.visible_logical_range()? else {
            return Ok(None);
        };
        let Some(last_index) = self.domain.last_index() else {
            return Ok(None);
        };

        let from = range.from().get().floor().max(0.0);
        let to = range.to().get().ceil().min(last_index.get() as f64);

        if from > to {
            return Ok(None);
        }

        let from_index = checked_logical_index(from)?;
        let to_index = checked_logical_index(to)?;

        let from = self
            .domain
            .time_at(from_index)
            .ok_or(TimeScaleError::LogicalIndexOutOfRange)?;
        let to = self
            .domain
            .time_at(to_index)
            .ok_or(TimeScaleError::LogicalIndexOutOfRange)?;

        Ok(Some(TimePointRange { from, to }))
    }
}

fn checked_logical_index(value: f64) -> Result<LogicalIndex, TimeScaleError> {
    const MAX_PRECISE_INDEX: f64 = 4_503_599_627_370_495.0;

    if !value.is_finite() || !(-MAX_PRECISE_INDEX..=MAX_PRECISE_INDEX).contains(&value) {
        return Err(TimeScaleError::LogicalIndexOutOfRange);
    }

    Ok(LogicalIndex::new(value as i64))
}
