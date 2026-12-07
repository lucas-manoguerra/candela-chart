use crate::data::LogicalIndex;
use thiserror::Error;

const MAX_PRECISE_BASE_INDEX: i64 = 4_503_599_627_370_495;

/// A finite, potentially fractional position on the chart's logical time axis.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct LogicalCoordinate(f64);

impl LogicalCoordinate {
    pub fn new(value: f64) -> Result<Self, ScaleError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(ScaleError::NonFiniteLogicalCoordinate)
        }
    }

    pub fn from_index(index: LogicalIndex) -> Result<Self, ScaleError> {
        if index.get().unsigned_abs() > MAX_PRECISE_BASE_INDEX as u64 {
            return Err(ScaleError::LogicalCoordinatePrecisionLoss);
        }
        Self::new(index.get() as f64)
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A finite horizontal coordinate in the plot area's local pixel space.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct ScreenCoordinate(f64);

impl ScreenCoordinate {
    pub fn new(value: f64) -> Result<Self, ScaleError> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(ScaleError::NonFiniteScreenCoordinate)
        }
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// Errors returned when constructing or evaluating a horizontal scale transform.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ScaleError {
    #[error("plot width must be finite")]
    NonFinitePlotWidth,
    #[error("plot width must be greater than zero")]
    NonPositivePlotWidth,
    #[error("bar spacing must be finite")]
    NonFiniteBarSpacing,
    #[error("bar spacing must be greater than zero")]
    NonPositiveBarSpacing,
    #[error("right offset must be finite")]
    NonFiniteRightOffset,
    #[error("base logical index must not be negative")]
    NegativeBaseIndex,
    #[error("base logical index exceeds precise half-bar f64 range")]
    BaseIndexPrecisionLoss,
    #[error("logical index exceeds precise half-bar f64 range")]
    LogicalCoordinatePrecisionLoss,
    #[error("logical coordinate must be finite")]
    NonFiniteLogicalCoordinate,
    #[error("screen coordinate must be finite")]
    NonFiniteScreenCoordinate,
    #[error("coordinate transform produced a non-finite result")]
    NonFiniteTransformResult,
}

/// Immutable affine transform between logical bar coordinates and plot pixels.
///
/// The base index is the latest logical index in the current shared time domain.
/// Positive right offsets move data left and reserve empty space to the right.
/// Logical coordinates may be fractional or outside the loaded data range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScaleTransform {
    plot_width: f64,
    bar_spacing: f64,
    right_offset: f64,
    base_index: LogicalIndex,
}

impl HorizontalScaleTransform {
    pub fn new(
        plot_width: f64,
        bar_spacing: f64,
        right_offset: f64,
        base_index: LogicalIndex,
    ) -> Result<Self, ScaleError> {
        if !plot_width.is_finite() {
            return Err(ScaleError::NonFinitePlotWidth);
        }
        if plot_width <= 0.0 {
            return Err(ScaleError::NonPositivePlotWidth);
        }
        if !bar_spacing.is_finite() {
            return Err(ScaleError::NonFiniteBarSpacing);
        }
        if bar_spacing <= 0.0 {
            return Err(ScaleError::NonPositiveBarSpacing);
        }
        if !right_offset.is_finite() {
            return Err(ScaleError::NonFiniteRightOffset);
        }
        if base_index.get() < 0 {
            return Err(ScaleError::NegativeBaseIndex);
        }
        if base_index.get() > MAX_PRECISE_BASE_INDEX {
            return Err(ScaleError::BaseIndexPrecisionLoss);
        }

        Ok(Self {
            plot_width,
            bar_spacing,
            right_offset,
            base_index,
        })
    }

    /// Maps a logical bar coordinate to the center of its allocated bar slot.
    pub fn logical_to_screen(
        self,
        logical: LogicalCoordinate,
    ) -> Result<ScreenCoordinate, ScaleError> {
        let base_index = self.base_index.get() as f64;
        let distance_from_right = base_index + self.right_offset - logical.get();
        let coordinate = self.plot_width - 1.0 - (distance_from_right + 0.5) * self.bar_spacing;

        ScreenCoordinate::new(coordinate).map_err(|_| ScaleError::NonFiniteTransformResult)
    }

    /// Maps a plot pixel coordinate back to its continuous logical coordinate.
    ///
    /// This is the mathematical inverse of logical_to_screen. It does not
    /// round, snap to a bar, or clamp to the plot bounds.
    pub fn screen_to_logical(
        self,
        coordinate: ScreenCoordinate,
    ) -> Result<LogicalCoordinate, ScaleError> {
        let base_index = self.base_index.get() as f64;
        let logical = base_index
            + self.right_offset
            + 0.5
            + (coordinate.get() - (self.plot_width - 1.0)) / self.bar_spacing;

        LogicalCoordinate::new(logical).map_err(|_| ScaleError::NonFiniteTransformResult)
    }

    pub const fn plot_width(self) -> f64 {
        self.plot_width
    }

    pub const fn bar_spacing(self) -> f64 {
        self.bar_spacing
    }

    pub const fn right_offset(self) -> f64 {
        self.right_offset
    }

    pub const fn base_index(self) -> LogicalIndex {
        self.base_index
    }
}
