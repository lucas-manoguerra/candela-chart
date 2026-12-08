use super::{
    PriceCoordinate, PriceScale, PriceScaleError, PriceScaleMode, PriceTickMarkError,
    PriceTickSpanCalculator, PriceTransform,
};

const MAX_PRICE_TICK_MARKS: f64 = 10_000.0;
const TICK_INDEX_EPSILON: f64 = 2.0 * f64::EPSILON;

/// One price-axis tick in transformed logical space and plot-local pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceTickMark {
    logical: f64,
    coordinate: PriceCoordinate,
}

impl PriceTickMark {
    /// Returns the tick value in the price scale's transformed logical space.
    pub const fn logical(self) -> f64 {
        self.logical
    }

    /// Returns the tick's vertical coordinate in plot-local pixels.
    pub const fn coordinate(self) -> PriceCoordinate {
        self.coordinate
    }
}

/// Reusable builder for linear price-axis tick marks.
///
/// The builder retains its output allocations between rebuilds and commits a new set of marks only on success. Values are
/// aligned to integer multiples of `min_move` in transformed logical space.
/// Logarithmic scales are intentionally rejected until nonlinear dynamic
/// interval selection is implemented.
#[derive(Debug, Default)]
pub struct PriceTickMarkBuilder {
    marks: Vec<PriceTickMark>,
    scratch: Vec<PriceTickMark>,
}

impl PriceTickMarkBuilder {
    /// Creates an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds marks for the supplied scale and returns them in ascending
    /// logical-value order.
    ///
    /// `min_move` is expressed in transformed logical units (for percentage
    /// and indexed scales this is normally one percentage/index point).
    /// `minimum_pixel_spacing` controls the desired vertical distance between
    /// adjacent labels and is converted into logical units using the actual
    /// coordinate distance between the scale endpoints.
    pub fn rebuild(
        &mut self,
        scale: &PriceScale,
        transform: &PriceTransform,
        min_move: f64,
        minimum_pixel_spacing: f64,
    ) -> Result<&[PriceTickMark], PriceTickMarkError> {
        self.scratch.clear();

        if !minimum_pixel_spacing.is_finite() || minimum_pixel_spacing <= 0.0 {
            return Err(PriceTickMarkError::InvalidMinimumPixelSpacing);
        }
        if scale.mode() == PriceScaleMode::Logarithmic {
            return Err(PriceTickMarkError::UnsupportedLogarithmicMode);
        }

        let range = scale.range();
        let raw_min = transform.from_logical(range.min())?;
        let raw_max = transform.from_logical(range.max())?;
        let min_coordinate = scale.price_to_coordinate(raw_min, transform)?;
        let max_coordinate = scale.price_to_coordinate(raw_max, transform)?;
        let coordinate_span = (max_coordinate.get() - min_coordinate.get()).abs();
        if !coordinate_span.is_finite() || coordinate_span <= 0.0 {
            return Err(PriceTickMarkError::InvalidCoordinateSpan);
        }

        let minimum_logical_spacing = range.span() * (minimum_pixel_spacing / coordinate_span);
        let tick_span = PriceTickSpanCalculator::calculate(minimum_logical_spacing, min_move)?;

        let minimum_index_ratio = range.min() / tick_span;
        let maximum_index_ratio = range.max() / tick_span;
        if !minimum_index_ratio.is_finite() || !maximum_index_ratio.is_finite() {
            return Err(PriceTickMarkError::TickIndexPrecisionExhausted);
        }
        let first_index = aligned_tick_index(minimum_index_ratio, true);
        let last_index = aligned_tick_index(maximum_index_ratio, false);
        let mark_count = (last_index - first_index + 1.0).max(0.0);
        if !mark_count.is_finite() || mark_count > MAX_PRICE_TICK_MARKS {
            return Err(PriceTickMarkError::TooManyMarks);
        }

        if mark_count > 1.0 && first_index.abs() >= 9_007_199_254_740_992.0 {
            return Err(PriceTickMarkError::TickIndexPrecisionExhausted);
        }

        for offset in 0..(mark_count as usize) {
            let index = first_index + offset as f64;
            let logical = (index * tick_span).clamp(range.min(), range.max());
            if !logical.is_finite() {
                self.scratch.clear();
                return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
            }

            let raw_price = transform.from_logical(logical)?;
            let coordinate = scale.price_to_coordinate(raw_price, transform)?;
            self.scratch.push(PriceTickMark {
                logical,
                coordinate,
            });
        }

        std::mem::swap(&mut self.marks, &mut self.scratch);
        self.scratch.clear();
        Ok(&self.marks)
    }

    /// Returns the marks from the most recent successful rebuild.
    pub fn marks(&self) -> &[PriceTickMark] {
        &self.marks
    }

    /// Clears generated marks while retaining the allocated capacity.
    pub fn reset(&mut self) {
        self.marks.clear();
        self.scratch.clear();
    }
}

fn aligned_tick_index(ratio: f64, round_up: bool) -> f64 {
    let nearest = ratio.round();
    let tolerance = TICK_INDEX_EPSILON * ratio.abs().max(1.0);
    if (ratio - nearest).abs() <= tolerance {
        nearest
    } else if round_up {
        ratio.ceil()
    } else {
        ratio.floor()
    }
}
